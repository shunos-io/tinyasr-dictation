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
use crate::macos::{
    HotkeyEvent, PasteOutcome, install_fn_key_listener, is_accessibility_trusted, paste_text,
};
use crate::menubar::{
    LangMenuItem, STATE_COPIED, STATE_IDLE, STATE_LOADING, STATE_NO_ACCESSIBILITY, STATE_RECORDING,
    STATE_TRANSCRIBING,
};

struct LangPreset {
    id: &'static str,
    title: &'static str,
    short_tag: &'static str,
    model_file: &'static str,
    lang: &'static str,
}

const LANG_PRESETS: &[LangPreset] = &[
    LangPreset {
        id: "zh-Hans",
        title: "中国語（簡体字）",
        short_tag: "中",
        model_file: "zh.tzf",
        lang: "zh-Hans",
    },
    LangPreset {
        id: "zh-Hant",
        title: "中国語（繁体字）",
        short_tag: "繁",
        model_file: "zh.tzf",
        lang: "zh-Hant",
    },
    LangPreset {
        id: "ja",
        title: "日本語",
        short_tag: "日",
        model_file: "ja.tzf",
        lang: "ja",
    },
    LangPreset {
        id: "en",
        title: "英語",
        short_tag: "EN",
        model_file: "en-es-it-pt.tzf",
        lang: "en",
    },
];

enum WorkerEvent {
    Hotkey(HotkeyEvent),
    SwitchLang(usize),
}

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
    explicit_model_or_lang: bool,
    context_phrases: Vec<String>,
}

fn default_asset_path(filename: &str) -> PathBuf {
    if let Ok(custom_dir) = env::var("TINYASR_MODELS_DIR") {
        let custom = PathBuf::from(custom_dir).join(filename);
        if custom.exists() {
            return custom;
        }
    }
    let cwd_local = PathBuf::from("models").join(filename);
    if cwd_local.exists() {
        return cwd_local;
    }
    if let Some(bundle_path) = bundle_asset_path(filename) {
        return bundle_path;
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("models")
        .join(filename)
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
    let mut explicit_model_or_lang = false;
    let mut context_phrases: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--model" => {
                model = PathBuf::from(args.next().ok_or("--model requires a path")?);
                explicit_model_or_lang = true;
            }
            "--vad" => vad = PathBuf::from(args.next().ok_or("--vad requires a path")?),
            "--para" => para = Some(PathBuf::from(args.next().ok_or("--para requires a path")?)),
            "--no-para" => para = None,
            "--lang" => {
                lang = args.next().ok_or("--lang requires a code")?;
                explicit_model_or_lang = true;
            }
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
        explicit_model_or_lang,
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

fn build_lang_menu_items() -> Vec<LangMenuItem> {
    LANG_PRESETS
        .iter()
        .map(|p| LangMenuItem {
            title: p.title,
            short_tag: p.short_tag,
            available: default_asset_path(p.model_file).exists(),
        })
        .collect()
}

fn run_app() -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg =
        parse_args().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;

    if !cfg.explicit_model_or_lang
        && let Some(saved_idx) = load_saved_lang_idx()
    {
        let p = &LANG_PRESETS[saved_idx];
        let saved_model = default_asset_path(p.model_file);
        if saved_model.exists() {
            cfg.model = saved_model;
            cfg.lang = p.lang.to_string();
        }
    }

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

    let menu_items = build_lang_menu_items();
    let initial_lang_idx = LANG_PRESETS
        .iter()
        .position(|p| p.lang == cfg.lang)
        .unwrap_or(0);

    if !is_accessibility_trusted() {
        let msg = "Accessibility permission is required to monitor the Fn key and send Cmd+V. Enable this binary in System Settings > Privacy & Security > Accessibility.";
        if !std::io::stdout().is_terminal() && !std::io::stderr().is_terminal() {
            log_err(&format!("[error] {msg}"));
            menubar::run_menu_bar(STATE_NO_ACCESSIBILITY, &menu_items, initial_lang_idx, |_| {});
            return Ok(());
        }
        return Err(msg.into());
    }

    let (mut models, load_ms) =
        load_asr_models(&cfg.model, &cfg.vad, cfg.para.as_deref(), cfg.threads, &cfg.lang, cfg.beam)?;
    let mut active_model = cfg.model.clone();
    let langs = models.langs();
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

    let (wk_tx, wk_rx) = mpsc::channel::<WorkerEvent>();
    let wk_tx_hk = wk_tx.clone();

    let recorder = AudioRecorder::spawn();
    let min_samples = (SAMPLE_RATE as u64 * cfg.min_ms / 1000) as usize;
    let restore_delay = Duration::from_millis(cfg.restore_delay_ms);
    let mut lang = cfg.lang.clone();
    let vad_path = cfg.vad.clone();
    let para_path = cfg.para.clone();
    let threads = cfg.threads;
    let beam = cfg.beam;
    let no_paste = cfg.no_paste;
    let context_owned = cfg.context_phrases.clone();

    thread::spawn(move || {
        let context_refs: Vec<&str> = context_owned.iter().map(String::as_str).collect();
        let mut is_recording = false;

        while let Ok(ev) = wk_rx.recv() {
            match ev {
                WorkerEvent::SwitchLang(idx) => {
                    if is_recording || idx >= LANG_PRESETS.len() {
                        continue;
                    }
                    let preset = &LANG_PRESETS[idx];
                    let target_model = default_asset_path(preset.model_file);
                    if !target_model.exists() {
                        log_err(&format!("[lang] model missing: {}", target_model.display()));
                        continue;
                    }
                    if target_model == active_model {
                        lang = preset.lang.to_string();
                        save_lang_id(preset.id);
                        menubar::set_active_lang_and_state(idx, STATE_IDLE);
                        log_out(&format!("[lang] selected={} (same model, 0 ms)", preset.lang));
                        continue;
                    }
                    menubar::set_state(STATE_LOADING);
                    let switched = match load_asr_models(
                        &target_model,
                        &vad_path,
                        para_path.as_deref(),
                        threads,
                        preset.lang,
                        beam,
                    ) {
                        Ok((new_models, ms)) => {
                            models = new_models;
                            let new_langs = models.langs();
                            active_model = target_model.clone();
                            lang = preset.lang.to_string();
                            save_lang_id(preset.id);
                            log_out(&format!(
                                "[lang] switched | model={} | langs={new_langs:?} | selected={} | load={ms:.1} ms",
                                target_model.display(),
                                preset.lang
                            ));
                            true
                        }
                        Err(err) => {
                            log_err(&format!("[lang] switch failed: {err}"));
                            false
                        }
                    };
                    if switched {
                        menubar::set_active_lang_and_state(idx, STATE_IDLE);
                    } else {
                        menubar::set_state(STATE_IDLE);
                    }
                }
                WorkerEvent::Hotkey(HotkeyEvent::FnDown) => {
                    if is_recording {
                        continue;
                    }
                    is_recording = true;
                    menubar::set_state(STATE_RECORDING);
                    log_err("[rec] start (Fn down)");
                    recorder.start();
                }
                WorkerEvent::Hotkey(HotkeyEvent::FnUp) => {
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
                    let mut flashed_copied = false;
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
                                match paste_text(&text, restore_delay) {
                                    Ok(PasteOutcome::Pasted) => {}
                                    Ok(PasteOutcome::CopiedOnly { reason }) => {
                                        log_out(&format!(
                                            "[paste] no editable cursor -> copied to clipboard ({reason})"
                                        ));
                                        menubar::flash_state(
                                            STATE_COPIED,
                                            STATE_IDLE,
                                            Duration::from_millis(1500),
                                        );
                                        flashed_copied = true;
                                    }
                                    Err(err) => {
                                        log_err(&format!("[paste] failed: {err}"));
                                    }
                                }
                            }
                        }
                        Err(err) => {
                            log_err(&format!("[asr] error: {err}"));
                        }
                    }
                    if !flashed_copied {
                        menubar::set_state(STATE_IDLE);
                    }
                }
            }
        }
    });

    let _tap_guard = install_fn_key_listener(move |ev| {
        let _ = wk_tx_hk.send(WorkerEvent::Hotkey(ev));
    })?;
    menubar::run_menu_bar(STATE_IDLE, &menu_items, initial_lang_idx, move |idx| {
        let _ = wk_tx.send(WorkerEvent::SwitchLang(idx));
    });
    Ok(())
}

fn load_asr_models(
    model_path: &Path,
    vad_path: &Path,
    para_path: Option<&Path>,
    threads: usize,
    lang: &str,
    beam: usize,
) -> Result<(Models, f64), String> {
    let t_load = Instant::now();
    let mut models = Models::load_file(model_path, vad_path)
        .map_err(|e| format!("Models::load_file failed: {e} (run ./scripts/fetch-models.sh if models are missing)"))?;
    if let Some(pp) = para_path
        && let Err(err) = models.set_para_file(Some(pp))
    {
        log_err(&format!("[warn] Models::set_para_file skipped for {}: {err}", model_path.display()));
    }
    models.set_threads(threads);
    // Validate selected language upfront instead of waiting until the first Fn key press.
    let _ = Transcription::new(&models, lang, beam)
        .map_err(|e| format!("invalid --lang '{lang}': {e}"))?;
    Ok((models, t_load.elapsed().as_secs_f64() * 1000.0))
}

fn lang_pref_path() -> Option<PathBuf> {
    let home = env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/Application Support/tinyasr-dictation/last-lang"))
}

fn load_saved_lang_idx() -> Option<usize> {
    let id = fs::read_to_string(lang_pref_path()?).ok()?;
    let trimmed = id.trim();
    LANG_PRESETS.iter().position(|p| p.id == trimmed)
}

pub(crate) fn ensure_parent_dir(path: &Path) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
}

fn save_lang_id(id: &str) {
    let Some(path) = lang_pref_path() else {
        return;
    };
    ensure_parent_dir(&path);
    let _ = fs::write(path, id);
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
    ensure_parent_dir(&path);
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
