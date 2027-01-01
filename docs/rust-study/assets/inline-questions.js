(function () {
  var REPO = 'shunos-io/tinyasr-dictation';
  var LABEL = 'study-question';
  var ISSUE_URL_PREFIX = 'https://github.com/' + REPO + '/issues/';
  var NEW_ISSUE_URL = 'https://github.com/' + REPO + '/issues/new';
  var API_URL = 'https://api.github.com/repos/' + REPO + '/issues?labels=' + encodeURIComponent(LABEL) + '&state=open&per_page=100';

  var openPanelState = null;

  function fnv1aHex(str) {
    var h = 0x811c9dc5;
    for (var i = 0; i < str.length; i++) {
      h ^= str.charCodeAt(i);
      h = Math.imul(h, 0x01000193);
    }
    return ('00000000' + (h >>> 0).toString(16)).slice(-8);
  }

  function canonicalPath() {
    var path = window.location.pathname || '/';
    if (path.endsWith('/index.html')) {
      path = path.slice(0, -'index.html'.length);
    }
    return path;
  }

  function sourceFileHint(path) {
    var name = path.split('/').filter(Boolean).pop() || '';
    if (!name || name === 'tinyasr-dictation' || name === 'index.html') {
      return 'docs/rust-study/README.md';
    }
    if (name.endsWith('.html')) {
      return 'docs/rust-study/' + name.slice(0, -'.html'.length) + '.md';
    }
    return 'docs/rust-study/README.md';
  }

  function cleanText(el) {
    var clone = el.cloneNode(true);
    clone.querySelectorAll('.iq-add-btn, .iq-panel').forEach(function (n) {
      n.remove();
    });
    return (clone.textContent || '').replace(/\s+/g, ' ').trim();
  }

  function nearestHeading(el) {
    var cur = el;
    while (cur && cur.tagName !== 'MAIN') {
      var prev = cur.previousElementSibling;
      while (prev) {
        if (/^H[1-4]$/.test(prev.tagName)) {
          return cleanText(prev);
        }
        prev = prev.previousElementSibling;
      }
      cur = cur.parentElement;
    }
    return document.title.split(' - ')[0] || '章先頭';
  }

  function clamp(str, maxLen) {
    if (str.length <= maxLen) {
      return str;
    }
    return str.slice(0, maxLen - 1) + '…';
  }

  function closeOpenPanel() {
    if (!openPanelState) {
      return;
    }
    openPanelState.panel.remove();
    openPanelState.btn.setAttribute('aria-expanded', 'false');
    openPanelState = null;
  }

  function collectTargets(main) {
    var raw = main.querySelectorAll('h2, h3, p, blockquote, ul > li, ol > li, table');
    var targets = [];
    raw.forEach(function (el) {
      if (el.closest('.fd-demo, .utterances-section, .src-embed, .nav-wrapper')) {
        return;
      }
      if (el.tagName !== 'TABLE' && el.closest('table')) {
        return;
      }
      if (el.tagName === 'P' && el.closest('blockquote, li')) {
        return;
      }
      var text = cleanText(el);
      if (text.length < 2) {
        return;
      }
      var key = fnv1aHex(el.tagName + ':' + text.slice(0, 120));
      targets.push({ el: el, text: text, key: key });
    });
    return targets;
  }

  function updateButtonBadge(btn, issues) {
    if (issues.length > 0) {
      btn.setAttribute('data-has-issues', 'true');
      btn.textContent = '💬 ' + issues.length;
      btn.setAttribute('aria-label', 'この段落の質問 ' + issues.length + ' 件を確認・追加');
    } else {
      btn.removeAttribute('data-has-issues');
      btn.textContent = '+';
      btn.setAttribute('aria-label', 'この段落に質問を追加');
    }
  }

  function openPanel(entry, btn, issuesByKey, pagePath, srcHint) {
    if (openPanelState && openPanelState.btn === btn) {
      closeOpenPanel();
      return;
    }
    closeOpenPanel();

    var panel = document.createElement('div');
    panel.className = 'iq-panel';

    var excerpt = document.createElement('p');
    excerpt.className = 'iq-excerpt';
    excerpt.textContent = '対象: ' + clamp(entry.text, 90);
    panel.appendChild(excerpt);

    var matched = issuesByKey[entry.key] || [];
    if (matched.length > 0) {
      var exTitle = document.createElement('p');
      exTitle.className = 'iq-existing-title';
      exTitle.textContent = '未対応の質問（' + matched.length + ' 件）';
      panel.appendChild(exTitle);

      var list = document.createElement('ul');
      list.className = 'iq-existing';
      matched.forEach(function (iss) {
        var li = document.createElement('li');
        var a = document.createElement('a');
        a.className = 'iq-issue-link';
        a.href = iss.url;
        a.target = '_blank';
        a.rel = 'noopener noreferrer';
        a.textContent = '#' + iss.number + ' ' + iss.title;
        li.appendChild(a);
        list.appendChild(li);
      });
      panel.appendChild(list);
    }

    var textareaId = 'iq-input-' + entry.key;
    var label = document.createElement('label');
    label.className = 'iq-label';
    label.setAttribute('for', textareaId);
    label.textContent = 'この箇所への質問・メモ';
    panel.appendChild(label);

    var textarea = document.createElement('textarea');
    textarea.id = textareaId;
    textarea.className = 'iq-textarea';
    textarea.placeholder = '例: この用語をもう少し噛み砕いて説明してほしい';
    panel.appendChild(textarea);

    var hint = document.createElement('p');
    hint.className = 'iq-hint';
    hint.textContent = '※ 送信を押すと公開 GitHub Issue（study-question）作成画面が開きます。個人情報や秘密情報は書かないでください。';
    panel.appendChild(hint);

    var actions = document.createElement('div');
    actions.className = 'iq-actions';

    var submitBtn = document.createElement('button');
    submitBtn.type = 'button';
    submitBtn.className = 'iq-btn iq-btn-primary';
    submitBtn.textContent = 'GitHub Issue で送信';

    var cancelBtn = document.createElement('button');
    cancelBtn.type = 'button';
    cancelBtn.className = 'iq-btn';
    cancelBtn.textContent = 'キャンセル';

    var status = document.createElement('p');
    status.className = 'iq-status';

    submitBtn.addEventListener('click', function () {
      var q = clamp(textarea.value.trim(), 1500);
      if (!q) {
        status.textContent = '質問内容を入力してください。';
        textarea.focus();
        return;
      }
      var heading = nearestHeading(entry.el);
      var quote = clamp(entry.text, 260).replace(/\n/g, ' ');
      var title = '[質問] ' + clamp(heading, 30) + ': ' + clamp(quote, 36);
      var body = [
        '### 質問',
        '',
        q,
        '',
        '---',
        '',
        '### 対象箇所（自動入力）',
        '',
        '- **ページ**: `' + pagePath + '`',
        '- **ソース候補**: `' + srcHint + '`',
        '- **見出し**: ' + heading,
        '- **段落 ID**: `' + entry.key + '`',
        '- **URL**: ' + window.location.href,
        '',
        '> ' + quote
      ].join('\n');

      var url = NEW_ISSUE_URL
        + '?labels=' + encodeURIComponent(LABEL)
        + '&title=' + encodeURIComponent(title)
        + '&body=' + encodeURIComponent(body);
      window.open(url, '_blank', 'noopener,noreferrer');
      status.textContent = 'Issue 作成画面を新しいタブで開きました。';
    });

    cancelBtn.addEventListener('click', function () {
      closeOpenPanel();
      btn.focus();
    });

    textarea.addEventListener('keydown', function (ev) {
      if (ev.key === 'Escape') {
        closeOpenPanel();
        btn.focus();
      }
    });

    actions.appendChild(submitBtn);
    actions.appendChild(cancelBtn);
    actions.appendChild(status);
    panel.appendChild(actions);

    if (entry.anchor.tagName === 'LI') {
      entry.anchor.appendChild(panel);
    } else {
      entry.anchor.after(panel);
    }

    btn.setAttribute('aria-expanded', 'true');
    openPanelState = { panel: panel, btn: btn };
    textarea.focus();
  }

  function loadExistingIssues(pagePath, entriesByKey) {
    if (!window.fetch) {
      return;
    }
    fetch(API_URL, { headers: { Accept: 'application/vnd.github+json' } })
      .then(function (res) {
        if (!res.ok) {
          return null;
        }
        return res.json();
      })
      .then(function (issues) {
        if (!Array.isArray(issues)) {
          return;
        }
        var grouped = {};
        issues.forEach(function (iss) {
          if (!iss || typeof iss.body !== 'string' || typeof iss.html_url !== 'string') {
            return;
          }
          if (!iss.html_url.startsWith(ISSUE_URL_PREFIX)) {
            return;
          }
          var pageMatch = iss.body.match(/\*\*ページ\*\*:\s*`([^`]+)`/);
          var keyMatch = iss.body.match(/\*\*段落 ID\*\*:\s*`([0-9a-f]{8})`/);
          if (!pageMatch || !keyMatch || pageMatch[1] !== pagePath) {
            return;
          }
          var k = keyMatch[1];
          if (!grouped[k]) {
            grouped[k] = [];
          }
          grouped[k].push({
            number: iss.number,
            title: String(iss.title || '質問'),
            url: iss.html_url
          });
        });
        Object.keys(grouped).forEach(function (k) {
          var list = entriesByKey[k];
          if (!list) {
            return;
          }
          list.forEach(function (item) {
            item.issues = grouped[k];
            updateButtonBadge(item.btn, grouped[k]);
          });
        });
      })
      .catch(function () {
        // Ignore offline/rate-limit errors silently; the + button still works.
      });
  }

  function boot() {
    var main = document.querySelector('.content main');
    if (!main) {
      return;
    }
    var pagePath = canonicalPath();
    var srcHint = sourceFileHint(pagePath);
    var targets = collectTargets(main);
    var issuesByKey = {};
    var entriesByKey = {};

    targets.forEach(function (entry) {
      var anchor = entry.el;
      if (entry.el.tagName === 'TABLE') {
        var wrap = document.createElement('div');
        wrap.className = 'iq-table-wrap';
        entry.el.parentNode.insertBefore(wrap, entry.el);
        wrap.appendChild(entry.el);
        anchor = wrap;
      }
      entry.anchor = anchor;
      anchor.classList.add('iq-target');
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'iq-add-btn';
      btn.setAttribute('aria-expanded', 'false');
      updateButtonBadge(btn, []);
      var item = { btn: btn, issues: [] };
      btn.addEventListener('click', function () {
        issuesByKey[entry.key] = item.issues;
        openPanel(entry, btn, issuesByKey, pagePath, srcHint);
      });
      anchor.appendChild(btn);
      if (!entriesByKey[entry.key]) {
        entriesByKey[entry.key] = [];
      }
      entriesByKey[entry.key].push(item);
    });

    loadExistingIssues(pagePath, entriesByKey);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
