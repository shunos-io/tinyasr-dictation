#!/usr/bin/env python3
"""Prepare docs/rust-study/ as an mdBook site for GitHub Pages.

- Keeps local VS Code relative links in docs/rust-study/ untouched.
- Rewrites ../../<file>#L.. links to GitHub blob URLs so links jump straight to source lines on the web.
- Converts GitHub Alert blockquotes (> [!TIP] etc.) into clean Markdown labels for mdBook.
- Generates SUMMARY.md, book.toml, and a small Mermaid renderer script.
"""

from pathlib import Path
import os
import re
import shutil

ROOT = Path(__file__).resolve().parent.parent
SRC_DIR = ROOT / "docs" / "rust-study"
OUT_DIR = Path(os.environ.get("MDBOOK_OUT_DIR", ROOT / ".pages-build"))
BOOK_SRC = OUT_DIR / "src"
REPO = os.environ.get("GITHUB_REPOSITORY", "shunos-io/tinyasr-dictation")
BRANCH = os.environ.get("GITHUB_REF_NAME", "main")
BLOB_BASE = f"https://github.com/{REPO}/blob/{BRANCH}/"

ALERT_LABELS = {
    "TIP": "**ヒント**",
    "NOTE": "**補足**",
    "IMPORTANT": "**重要**",
    "WARNING": "**注意**",
    "CAUTION": "**警告**",
}

CHAPTERS = [
    ("README.md", "はじめに（全体像・目次）"),
    ("01-overview-and-cargo.md", "第1章: プロジェクト全体像と Cargo.toml"),
    ("02-cli-and-errors.md", "第2章: struct / Option / Result と CLI 引数パース"),
    ("03-audio-and-generics.md", "第3章: 音声処理・スライス・クロージャ・単体テスト"),
    ("04-concurrency-and-drop.md", "第4章: スレッド・mpsc・Arc<Mutex<T>>・Drop"),
    ("05-ffi-and-unsafe.md", "第5章: FFI・unsafe と macOS API 連携"),
    ("06-exercises.md", "第6章: 手を動かすリファクタリング・機能追加課題"),
]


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


def main() -> None:
    if OUT_DIR.exists():
        shutil.rmtree(OUT_DIR)
    BOOK_SRC.mkdir(parents=True, exist_ok=True)

    for filename, _ in CHAPTERS:
        src = SRC_DIR / filename
        if not src.exists():
            raise FileNotFoundError(f"Missing chapter file: {src}")
        content = src.read_text(encoding="utf-8")
        (BOOK_SRC / filename).write_text(rewrite_links(content), encoding="utf-8")

    summary_lines = [
        "# Summary",
        "",
        f"[はじめに（全体像・目次）](README.md)",
        "",
        "# 学習章",
        "",
    ]
    for filename, title in CHAPTERS[1:]:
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

    book_toml = f"""[book]
title = "tinyasr-dictation で学ぶ Rust 入門"
language = "ja"
src = "src"

[output.html]
git-repository-url = "https://github.com/{REPO}"
edit-url-template = "https://github.com/{REPO}/edit/{BRANCH}/docs/rust-study/{{path}}"
additional-js = ["mermaid-init.js"]
"""
    (OUT_DIR / "book.toml").write_text(book_toml, encoding="utf-8")
    print(f"[prepare-pages] generated mdBook source at {OUT_DIR} ({len(CHAPTERS)} pages)")


if __name__ == "__main__":
    main()
