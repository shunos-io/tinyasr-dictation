mod audio;
mod macos;
mod menubar;

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use tinyasr::{DEFAULT_BEAM, DEFAULT_CONTEXT_SCORE, Models, SAMPLE_RATE, Transcription, Word};

use crate::audio::AudioRecorder;
use crate::macos::{HotkeyEvent, install_fn_key_listener, is_accessibility_trusted, paste_text};
use crate::menubar::{STATE_IDLE, STATE_NO_ACCESSIBILITY, STATE_RECORDING, STATE_TRANSCRIBING};

struct Config {
    model: PathBuf,
    vad: PathBuf,
    para: Option<PathBuf>,
    lang: String,
    threads: usize,
    beam: usize,
    min_ms: u64,
    restore_delay_ms: u64,
    no_paste: bool,
    check_permissions: bool,
    context_phrases: Vec<String>,
}

fn default_asset_path(filename: &str) -> PathBuf {
    let manifest_rel = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("models")
        .join(filename);
    let cwd_local = PathBuf::from("models").join(filename);
    if let Ok(custom_dir) = env::var("TINYASR_MODELS_DIR") {
        let custom = PathBuf::from(custom_dir).join(filename);
        if custom.exists() {
            return custom;
        }
    }
    if cwd_local.exists() {
        return cwd_local;
    }
    if let Some(bundle_path) = bundle_asset_path(filename) {
        return bundle_path;
    }
    if manifest_rel.exists() {
        return manifest_rel;
    }
    manifest_rel
}

fn parse_args() -> Result<Config, String> {
    let mut args = env::args().skip(1);
    let mut model = default_asset_path("zh.tzf");
    let mut vad = default_asset_path("silero_vad.onnx");
    let mut para: Option<PathBuf> = Some(default_asset_path("tinypar.tpar")).filter(|p| p.exists());
    let mut lang = "zh-Hans".to_string();
    let mut threads: usize = 4;
    let mut beam: usize = DEFAULT_BEAM;
    let mut min_ms: u64 = 250;
    let mut restore_delay_ms: u64 = 250;
    let mut no_paste = false;
    let mut check_permissions = false;
    let mut context_phrases: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--model" => model = PathBuf::from(args.next().ok_or("--model requires a path")?),
            "--vad" => vad = PathBuf::from(args.next().ok_or("--vad requires a path")?),
            "--para" => para = Some(PathBuf::from(args.next().ok_or("--para requires a path")?)),
            "--no-para" => para = None,
            "--lang" => lang = args.next().ok_or("--lang requires a code")?,
            "--threads" => {
                let v = args.next().ok_or("--threads requires a number")?;
                threads = v.parse().map_err(|_| format!("invalid --threads: {v}"))?;
            }
            "--beam" => {
                let v = args.next().ok_or("--beam requires a number")?;
                beam = v.parse().map_err(|_| format!("invalid --beam: {v}"))?;
            }
            "--min-ms" => {
                let v = args.next().ok_or("--min-ms requires a number")?;
                min_ms = v.parse().map_err(|_| format!("invalid --min-ms: {v}"))?;
            }
            "--restore-delay-ms" => {
                let v = args.next().ok_or("--restore-delay-ms requires a number")?;
                restore_delay_ms = v
                    .parse()
                    .map_err(|_| format!("invalid --restore-delay-ms: {v}"))?;
            }
            "--context" => {
                let phrase = args.next().ok_or("--context requires a phrase")?;
                let clean = phrase.trim();
                if !clean.is_empty() {
                    context_phrases.push(clean.to_string());
                }
            }
            "--context-file" => {
                let path = PathBuf::from(args.next().ok_or("--context-file requires a path")?);
                let content = fs::read_to_string(&path)
                    .map_err(|e| format!("failed to read context file {}: {e}", path.display()))?;
                for line in content.lines() {
                    let clean = line.trim();
                    if !clean.is_empty() && !clean.starts_with('#') {
                        context_phrases.push(clean.to_string());
                    }
                }
            }
            "--no-paste" => no_paste = true,
            "--check-permissions" => check_permissions = true,
            "-h" | "--help" => {
                return Err(
                    "Usage: tinyasr-dictation [--model path] [--vad path] [--para path | --no-para] [--lang code] [--threads N] [--beam N] [--min-ms N] [--restore-delay-ms N] [--context phrase]... [--context-file path] [--no-paste] [--check-permissions]".to_string(),
                );
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    Ok(Config {
        model,
        vad,
        para,
        lang,
        threads: threads.max(1),
        beam: beam.max(1),
        min_ms,
        restore_delay_ms,
        no_paste,
        check_permissions,
        context_phrases,
    })
}

fn format_words(words: &[Word]) -> String {
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        if i > 0 && !w.join && !out.ends_with('\n') {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
    out.trim().to_string()
}

fn transcribe_pcm(
    models: &Models,
    lang: &str,
    beam: usize,
    context_phrases: &[&str],
    pcm: &[f32],
) -> Result<String, String> {
    let mut tr = Transcription::new(models, lang, beam)?;
    if !context_phrases.is_empty() {
        tr.set_context_phrases(context_phrases, DEFAULT_CONTEXT_SCORE);
    }
    tr.push(pcm);
    tr.finish();
    let mut all_words = Vec::new();
    for piece in tr {
        all_words.extend(piece);
    }
    Ok(format_words(&all_words))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match run_app() {
        Ok(()) => Ok(()),
        Err(err) => {
            log_err(&format!("[error] {err}"));
            Err(err)
        }
    }
}

fn run_app() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = parse_args().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;

    if cfg.check_permissions {
        let ax = is_accessibility_trusted();
        println!("accessibility_trusted={ax}");
        if !ax {
            println!(
                "Grant permission in System Settings > Privacy & Security > Accessibility."
            );
        }
        return Ok(());
    }

    if !is_accessibility_trusted() {
        let msg = "Accessibility permission is required to monitor the Fn key and send Cmd+V. Enable this binary in System Settings > Privacy & Security > Accessibility.";
        if !std::io::stdout().is_terminal() && !std::io::stderr().is_terminal() {
            log_err(&format!("[error] {msg}"));
            menubar::run_menu_bar(STATE_NO_ACCESSIBILITY, "権限未付与（再起動後に有効）");
            return Ok(());
        }
        return Err(msg.into());
    }

    let t_load = Instant::now();
    let mut models = Models::load_file(&cfg.model, &cfg.vad)
        .map_err(|e| format!("Models::load_file failed: {e} (run ./scripts/fetch-models.sh if models are missing)"))?;
    if let Some(para_path) = cfg.para.as_deref() {
        models
            .set_para_file(Some(para_path))
            .map_err(|e| format!("Models::set_para_file failed: {e}"))?;
    }
    models.set_threads(cfg.threads);
    let load_ms = t_load.elapsed().as_secs_f64() * 1000.0;

    let langs = models.langs();
    // Validate selected language upfront instead of waiting until the first Fn key press.
    let _ = Transcription::new(&models, &cfg.lang, cfg.beam)
        .map_err(|e| format!("invalid --lang '{}': {e}", cfg.lang))?;
    log_out(&format!("[ready] tinyasr v{} | load={load_ms:.1} ms", tinyasr::version()));
    log_out(&format!("[ready] model={} | langs={langs:?} | selected={}", cfg.model.display(), cfg.lang));
    log_out(&format!(
        "[ready] threads={} | beam={} | min_ms={} | paste={} | context_phrases={}",
        cfg.threads,
        cfg.beam,
        cfg.min_ms,
        !cfg.no_paste,
        cfg.context_phrases.len()
    ));
    log_out("[ready] Hold Fn to record, release to transcribe. Press Ctrl+C to quit.");
    log_out("[hint] Set System Settings > Keyboard > 'Press 🌐 key to' to 'Do Nothing' to avoid conflicts.");

    let (tx, rx) = mpsc::channel::<HotkeyEvent>();
    let recorder = AudioRecorder::spawn();
    let min_samples = (SAMPLE_RATE as u64 * cfg.min_ms / 1000) as usize;
    let restore_delay = Duration::from_millis(cfg.restore_delay_ms);
    let lang = cfg.lang.clone();
    let beam = cfg.beam;
    let no_paste = cfg.no_paste;
    let context_owned = cfg.context_phrases.clone();

    thread::spawn(move || {
        let context_refs: Vec<&str> = context_owned.iter().map(String::as_str).collect();
        let mut is_recording = false;

        while let Ok(ev) = rx.recv() {
            match ev {
                HotkeyEvent::FnDown => {
                    if is_recording {
                        continue;
                    }
                    is_recording = true;
                    menubar::set_state(STATE_RECORDING);
                    log_err("[rec] start (Fn down)");
                    recorder.start();
                }
                HotkeyEvent::FnUp => {
                    if !is_recording {
                        continue;
                    }
                    is_recording = false;
                    let pcm = match recorder.stop() {
                        Ok(data) => data,
                        Err(err) => {
                            log_err(&format!("[rec] error: {err}"));
                            menubar::set_state(STATE_IDLE);
                            continue;
                        }
                    };
                    let dur_s = pcm.len() as f64 / SAMPLE_RATE as f64;
                    if pcm.len() < min_samples {
                        log_err(&format!(
                            "[rec] skipped (too short: {dur_s:.2}s < {:.2}s)",
                            cfg.min_ms as f64 / 1000.0
                        ));
                        menubar::set_state(STATE_IDLE);
                        continue;
                    }

                    menubar::set_state(STATE_TRANSCRIBING);
                    let t_asr = Instant::now();
                    match transcribe_pcm(&models, &lang, beam, &context_refs, &pcm) {
                        Ok(text) => {
                            let ms = t_asr.elapsed().as_secs_f64() * 1000.0;
                            let x_rt = if ms > 0.0 { dur_s / (ms / 1000.0) } else { 0.0 };
                            if text.is_empty() {
                                log_err(&format!("[asr] ({dur_s:.2}s -> {ms:.1}ms, {x_rt:.1}x) <no speech>"));
                                menubar::set_state(STATE_IDLE);
                                continue;
                            }
                            log_out(&format!("[asr] ({dur_s:.2}s -> {ms:.1}ms, {x_rt:.1}x) {text}"));
                            if !no_paste {
                                if let Err(err) = paste_text(&text, restore_delay) {
                                    log_err(&format!("[paste] failed: {err}"));
                                }
                            }
                        }
                        Err(err) => {
                            log_err(&format!("[asr] error: {err}"));
                        }
                    }
                    menubar::set_state(STATE_IDLE);
                }
            }
        }
    });

    let _tap_guard = install_fn_key_listener(tx)?;
    let model_name = cfg
        .model
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "model".to_string());
    let info_line = format!("モデル: {model_name} ({})", cfg.lang);
    menubar::run_menu_bar(STATE_IDLE, &info_line);
    Ok(())
}

fn bundle_asset_path(filename: &str) -> Option<PathBuf> {
    let exe = env::current_exe().ok()?;
    let macos_dir = exe.parent()?;
    let contents_dir = macos_dir.parent()?;
    let candidate = contents_dir.join("Resources").join("models").join(filename);
    candidate.exists().then_some(candidate)
}

pub(crate) fn app_log_path() -> Option<PathBuf> {
    let home = env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/Logs/tinyasr-dictation.log"))
}

fn append_app_log(line: &str) {
    // Only write to ~/Library/Logs when not attached to an interactive terminal (.app launch).
    if std::io::stdout().is_terminal() && std::io::stderr().is_terminal() {
        return;
    }
    let Some(path) = app_log_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

fn log_out(line: &str) {
    println!("{line}");
    append_app_log(line);
}

fn log_err(line: &str) {
    eprintln!("{line}");
    append_app_log(line);
}
