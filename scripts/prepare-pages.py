#!/usr/bin/env python3
"""Prepare docs/rust-study/ as an mdBook site for GitHub Pages.

- Keeps local VS Code relative links in docs/rust-study/ untouched.
- Rewrites ../../<file>#L.. links to GitHub blob URLs so links jump straight to source lines on the web.
- Converts GitHub Alert blockquotes (> [!TIP] etc.) into clean Markdown labels for mdBook.
- Generates SUMMARY.md, book.toml, and a small Mermaid renderer script.
"""

from pathlib import Path
import hashlib
import os
import re
import shutil

ROOT = Path(__file__).resolve().parent.parent
SRC_DIR = ROOT / "docs" / "rust-study"
ASSETS_DIR = SRC_DIR / "assets"
OUT_DIR = Path(os.environ.get("MDBOOK_OUT_DIR", ROOT / ".pages-build"))
BOOK_SRC = OUT_DIR / "src"
REPO = os.environ.get("GITHUB_REPOSITORY", "shunos-io/tinyasr-dictation")
BRANCH = os.environ.get("GITHUB_REF_NAME", "main")
BLOB_BASE = f"https://github.com/{REPO}/blob/{BRANCH}/"
FLOW_DEMO_MARKER = "<!-- FLOW_DEMO -->"

ALERT_LABELS = {
    "TIP": "**ヒント**",
    "NOTE": "**補足**",
    "IMPORTANT": "**重要**",
    "WARNING": "**注意**",
    "CAUTION": "**警告**",
}

INTRO_CHAPTERS = [
    ("README.md", "はじめに・全体像"),
    ("00-hello-world.md", "Hello, world! と基本の実行"),
]

MAIN_CHAPTERS = [
    ("05-overview-and-cargo.md", "プロジェクト全体像と Cargo.toml"),
    ("06-cli-and-errors.md", "struct / Option / Result と CLI 引数パース"),
    ("07-audio-and-generics.md", "音声処理・スライス・クロージャ・単体テスト"),
    ("08-concurrency-and-drop.md", "スレッド・mpsc・Arc<Mutex<T>>・Drop"),
    ("09-ffi-and-unsafe.md", "FFI・unsafe と macOS API 連携"),
    ("10-exercises.md", "手を動かすリファクタリング・機能追加課題"),
    ("11-derive-and-debug.md", "derive(Debug) と定番 derive"),
    ("12-std-fmt.md", "use std::fmt; の基本"),
    ("13-static-lifetime.md", "&'static str と 'static"),
    ("14-worker-handle-pattern.md", "tx リモコン構造体パターン"),
    ("15-std-thread.md", "use std::thread; の基本"),
]

SNIPPET_PAGES = [
    ("01-control-flow.md", "条件分岐（if / match）"),
    ("02-struct-enum.md", "struct・enum"),
    ("03-impl-and-methods.md", "impl（メソッド・Drop）"),
    ("04-option-result.md", "Option・Result・? 演算子"),
]

CHAPTERS = [
    *INTRO_CHAPTERS,
    *MAIN_CHAPTERS,
    *SNIPPET_PAGES,
]


REF_LINE_RE = re.compile(
    r"^参照:\s*\[([^\]]+)\]\(\.\./\.\./([^)#]+)#L(\d+)-L(\d+)\)\s*$"
)
LANG_BY_EXT = {
    ".rs": "rust",
    ".toml": "toml",
    ".sh": "sh",
    ".zsh": "sh",
    ".py": "python",
    ".js": "javascript",
    ".css": "css",
    ".html": "html",
    ".yml": "yaml",
    ".yaml": "yaml",
    ".json": "json",
    ".md": "markdown",
}


def embed_source_blocks(text: str) -> tuple[str, dict[str, str]]:
    """Replace lines after 参照: with unique tokens and return collapsible source snippets."""
    out_lines: list[str] = []
    blocks: dict[str, str] = {}
    for line in text.splitlines():
        out_lines.append(line)
        match = REF_LINE_RE.match(line.strip())
        if not match:
            continue
        _label, rel_path, start_s, end_s = match.groups()
        target = (ROOT / rel_path).resolve()
        if not target.exists() or ROOT not in target.parents:
            continue
        all_lines = target.read_text(encoding="utf-8").splitlines()
        start = int(start_s)
        end = int(end_s)
        if start < 1 or end > len(all_lines) or end < start:
            continue
        snippet = "\n".join(all_lines[start - 1 : end])
        longest_fence = max((len(m.group(0)) for m in re.finditer(r"`+", snippet)), default=2)
        fence = "`" * max(3, longest_fence + 1)
        lang = LANG_BY_EXT.get(target.suffix.lower(), "")
        fence_info = "rust,noplayground" if lang == "rust" else lang
        token = f"<!-- SRC_EMBED_{len(blocks)} -->"
        blocks[token] = "\n".join(
            [
                "",
                f'<details class="src-embed" data-start-line="{start}" data-end-line="{end}">',
                f'<summary>ソースコードを表示: <code>{rel_path}</code><span class="src-embed-range">L{start}-L{end}</span></summary>',
                "",
                f"{fence}{fence_info}",
                snippet,
                fence,
                "",
                "</details>",
            ]
        )
        out_lines.append(token)
    return "\n".join(out_lines) + ("\n" if text.endswith("\n") else ""), blocks


def make_rust_blocks_editable(text: str) -> str:
    """Turn standalone ```rust blocks with fn main() into ```rust,editable for mdBook."""

    def repl(match: re.Match[str]) -> str:
        body = match.group(1)
        if "fn main()" in body:
            return f"```rust,editable\n{body}```"
        return match.group(0)

    return re.sub(r"```rust\n(.*?)```", repl, text, flags=re.DOTALL)


def rewrite_links(text: str) -> str:
    # Convert GitHub-style alerts to readable mdBook blockquotes.
    for kind, label in ALERT_LABELS.items():
        text = re.sub(
            rf"^>\s*\[!{kind}\]\s*$",
            f"> {label}",
            text,
            flags=re.MULTILINE,
        )

    def repl(match: re.Match[str]) -> str:
        label = match.group(1)
        url = match.group(2)
        if url.startswith(("http://", "https://", "mailto:", "#")):
            return match.group(0)
        if url.startswith("../../"):
            rel_path = url[len("../../") :]
            return f"[{label}]({BLOB_BASE}{rel_path})"
        return match.group(0)

    return re.sub(r"\[([^\]]+)\]\(([^)]+)\)", repl, text)


def load_flow_demo_snippet() -> str:
    demo_html = ASSETS_DIR / "flow-demo.html"
    if not demo_html.exists():
        return ""
    raw = demo_html.read_text(encoding="utf-8")
    match = re.search(
        r"<!-- FLOW_DEMO_START -->\s*(.*?)\s*<!-- FLOW_DEMO_END -->",
        raw,
        flags=re.DOTALL,
    )
    if not match:
        raise ValueError(f"Missing FLOW_DEMO markers in {demo_html}")
    snippet = match.group(1)
    snippet = snippet.replace('data-source-base="../../../"', f'data-source-base="{BLOB_BASE}"')
    snippet = snippet.replace('href="../../../', f'href="{BLOB_BASE}')
    # Keep zero blank lines inside raw HTML so CommonMark/mdBook parses it as one HTML block.
    lines = [line.strip() for line in snippet.splitlines() if line.strip()]
    return "\n".join(lines)


def main() -> None:
    if OUT_DIR.exists():
        shutil.rmtree(OUT_DIR)
    BOOK_SRC.mkdir(parents=True, exist_ok=True)

    flow_demo_snippet = load_flow_demo_snippet()
    total_embeds = 0

    for filename, _ in CHAPTERS:
        src = SRC_DIR / filename
        if not src.exists():
            raise FileNotFoundError(f"Missing chapter file: {src}")
        content = src.read_text(encoding="utf-8")
        content, embed_blocks = embed_source_blocks(content)
        total_embeds += len(embed_blocks)
        rendered = rewrite_links(content)
        rendered = make_rust_blocks_editable(rendered)
        for token, block_md in embed_blocks.items():
            rendered = rendered.replace(token, block_md)
        if filename == "README.md" and FLOW_DEMO_MARKER in rendered:
            rendered = rendered.replace(FLOW_DEMO_MARKER, flow_demo_snippet)
        out_file = BOOK_SRC / filename
        out_file.parent.mkdir(parents=True, exist_ok=True)
        out_file.write_text(rendered, encoding="utf-8")

    additional_css = []
    additional_js = ["mermaid-init.js"]
    if ASSETS_DIR.exists():
        assets_out = BOOK_SRC / "assets"
        shutil.copytree(ASSETS_DIR, assets_out, dirs_exist_ok=True)
        standalone_html = assets_out / "flow-demo.html"
        if standalone_html.exists():
            html_txt = standalone_html.read_text(encoding="utf-8")
            html_txt = html_txt.replace('data-source-base="../../../"', f'data-source-base="{BLOB_BASE}"')
            html_txt = html_txt.replace('href="../../../', f'href="{BLOB_BASE}')
            standalone_html.write_text(html_txt, encoding="utf-8")
        for css_name in ("custom.css", "flow-demo.css", "code-embed.css", "inline-questions.css"):
            css_src = ASSETS_DIR / css_name
            if css_src.exists():
                data = css_src.read_bytes()
                digest = hashlib.sha256(data).hexdigest()[:8]
                hashed_name = f"{css_src.stem}.{digest}{css_src.suffix}"
                (OUT_DIR / hashed_name).write_bytes(data)
                additional_css.append(hashed_name)
        for js_name in ("flow-demo.js", "code-embed.js", "comments.js", "inline-questions.js"):
            js_src = ASSETS_DIR / js_name
            if js_src.exists():
                data = js_src.read_bytes()
                digest = hashlib.sha256(data).hexdigest()[:8]
                hashed_name = f"{js_src.stem}.{digest}{js_src.suffix}"
                (OUT_DIR / hashed_name).write_bytes(data)
                additional_js.append(hashed_name)

    summary_lines = [
        "# Summary",
        "",
        "# 導入",
        "",
    ]
    for filename, title in INTRO_CHAPTERS:
        summary_lines.append(f"- [{title}]({filename})")
        if filename == "00-hello-world.md":
            for s_file, s_title in SNIPPET_PAGES:
                summary_lines.append(f"- [{s_title}]({s_file})")
    summary_lines.extend(["", "# 本編（tinyasr-dictation）", ""])
    for filename, title in MAIN_CHAPTERS:
        summary_lines.append(f"- [{title}]({filename})")
    (BOOK_SRC / "SUMMARY.md").write_text("\n".join(summary_lines) + "\n", encoding="utf-8")

    # Small script to render ```mermaid blocks client-side in mdBook.
    mermaid_js = """
(function () {
  var blocks = document.querySelectorAll('code.language-mermaid');
  if (!blocks.length) return;
  blocks.forEach(function (code) {
    var pre = code.parentElement;
    var div = document.createElement('div');
    div.className = 'mermaid';
    div.textContent = code.textContent;
    pre.replaceWith(div);
  });
  var script = document.createElement('script');
  script.src = 'https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.min.js';
  script.onload = function () {
    mermaid.initialize({ startOnLoad: true, securityLevel: 'strict' });
    mermaid.run();
  };
  document.head.appendChild(script);
})();
""".strip() + "\n"
    (OUT_DIR / "mermaid-init.js").write_text(mermaid_js, encoding="utf-8")

    css_toml = ", ".join(f'"{name}"' for name in additional_css)
    js_toml = ", ".join(f'"{name}"' for name in additional_js)
    book_toml = f"""[book]
title = "tinyasr-dictation で学ぶ Rust 入門"
language = "ja"
src = "src"

[output.html]
git-repository-url = "https://github.com/{REPO}"
edit-url-template = "https://github.com/{REPO}/edit/{BRANCH}/docs/rust-study/{{path}}"
additional-css = [{css_toml}]
additional-js = [{js_toml}]

[output.html.playground]
editable = true
runnable = true
copyable = true
"""
    (OUT_DIR / "book.toml").write_text(book_toml, encoding="utf-8")
    print(f"[prepare-pages] generated mdBook source at {OUT_DIR} ({len(CHAPTERS)} pages, {total_embeds} embedded snippets)")


if __name__ == "__main__":
    main()
