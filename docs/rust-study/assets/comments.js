(function () {
  var REPO = 'shunos-io/tinyasr-dictation';
  var LABEL = 'study-question';

  function currentTheme() {
    var cls = document.documentElement.classList;
    if (cls.contains('coal') || cls.contains('navy') || cls.contains('ayu')) {
      return 'github-dark';
    }
    if (cls.contains('light') || cls.contains('rust')) {
      return 'github-light';
    }
    if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
      return 'github-dark';
    }
    return 'github-light';
  }

  function canonicalTerm() {
    var path = window.location.pathname || '/';
    if (path.endsWith('/index.html')) {
      path = path.slice(0, -'index.html'.length);
    }
    return path;
  }

  function syncTheme() {
    var frame = document.querySelector('iframe.utterances-frame');
    if (!frame || !frame.contentWindow) {
      return;
    }
    frame.contentWindow.postMessage(
      { type: 'set-theme', theme: currentTheme() },
      'https://utteranc.es'
    );
  }

  function mountComments() {
    var main = document.querySelector('.content main');
    if (!main || main.querySelector('.utterances-section')) {
      return;
    }

    var section = document.createElement('section');
    section.className = 'utterances-section';

    var heading = document.createElement('h2');
    heading.textContent = '質問・コメント';
    section.appendChild(heading);

    var note = document.createElement('p');
    note.className = 'utterances-note';
    note.textContent = '※ コメントは公開 GitHub Issues（study-question ラベル）に保存されます。個人情報や秘密情報は書かないでください。';
    section.appendChild(note);

    var mount = document.createElement('div');
    var script = document.createElement('script');
    script.src = 'https://utteranc.es/client.js';
    script.setAttribute('repo', REPO);
    script.setAttribute('issue-term', canonicalTerm());
    script.setAttribute('label', LABEL);
    script.setAttribute('theme', currentTheme());
    script.setAttribute('crossorigin', 'anonymous');
    script.async = true;
    mount.appendChild(script);
    section.appendChild(mount);

    main.appendChild(section);

    var observer = new MutationObserver(syncTheme);
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['class']
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', mountComments);
  } else {
    mountComments();
  }
})();
