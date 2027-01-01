(function () {
  var CHAP_RE = /^(第\d+章)\s*[:：]\s*(.+)$/;

  function formatToc() {
    var links = document.querySelectorAll('ol.chapter .chapter-item > a');
    if (!links.length) {
      return false;
    }
    var changed = false;
    links.forEach(function (a) {
      if (a.getAttribute('data-toc-formatted') === '1') {
        return;
      }
      var hiddenNum = a.querySelector('strong[aria-hidden="true"]');
      var clone = a.cloneNode(true);
      var cloneNum = clone.querySelector('strong[aria-hidden="true"]');
      if (cloneNum) {
        cloneNum.remove();
      }
      var raw = (clone.textContent || '').trim();
      var match = raw.match(CHAP_RE);
      if (!match) {
        a.setAttribute('data-toc-formatted', '1');
        return;
      }

      a.textContent = '';
      if (hiddenNum) {
        a.appendChild(hiddenNum);
      }

      var label = document.createElement('span');
      label.className = 'toc-chap';
      label.textContent = match[1];

      var sub = document.createElement('span');
      sub.className = 'toc-sub';
      sub.textContent = match[2];

      a.appendChild(label);
      a.appendChild(sub);
      a.setAttribute('data-toc-formatted', '1');
      changed = true;
    });
    return changed;
  }

  function boot() {
    formatToc();
    var target = document.getElementById('sidebar') || document.body;
    if (!target || !window.MutationObserver) {
      return;
    }
    var obs = new MutationObserver(function () {
      formatToc();
    });
    obs.observe(target, { childList: true, subtree: true });
    window.setTimeout(function () {
      obs.disconnect();
    }, 3000);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
