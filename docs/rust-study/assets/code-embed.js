(function () {
  function syncGutter(details) {
    var start = Number(details.getAttribute('data-start-line'));
    var end = Number(details.getAttribute('data-end-line'));
    if (!Number.isInteger(start) || !Number.isInteger(end) || end < start) {
      return;
    }

    var wrap = details.querySelector(':scope > .src-code-wrap');
    var pre = wrap ? wrap.querySelector(':scope > pre') : details.querySelector(':scope > pre');
    if (!pre) {
      return;
    }
    var code = pre.querySelector('code');
    if (!code) {
      return;
    }

    var gutter;
    if (!wrap) {
      wrap = document.createElement('div');
      wrap.className = 'src-code-wrap';
      gutter = document.createElement('div');
      gutter.className = 'src-gutter';
      gutter.setAttribute('aria-hidden', 'true');

      var nums = [];
      for (var i = start; i <= end; i++) {
        nums.push(String(i));
      }
      gutter.textContent = nums.join('\n');

      pre.parentNode.insertBefore(wrap, pre);
      wrap.appendChild(gutter);
      wrap.appendChild(pre);
    } else {
      gutter = wrap.querySelector(':scope > .src-gutter');
    }

    if (!gutter) {
      return;
    }

    var codeCS = window.getComputedStyle(code);
    gutter.style.fontFamily = codeCS.fontFamily;
    gutter.style.fontSize = codeCS.fontSize;
    gutter.style.lineHeight = codeCS.lineHeight;

    var preRect = pre.getBoundingClientRect();
    var codeRect = code.getBoundingClientRect();
    var padTop = (codeRect.top - preRect.top) + (parseFloat(codeCS.paddingTop) || 0);
    var padBottom = parseFloat(codeCS.paddingBottom) || 0;
    gutter.style.paddingTop = (padTop >= 0 ? padTop : parseFloat(codeCS.paddingTop) || 0) + 'px';
    gutter.style.paddingBottom = padBottom + 'px';
  }

  function boot() {
    var blocks = document.querySelectorAll('details.src-embed[data-start-line]');
    blocks.forEach(function (details) {
      details.addEventListener('toggle', function () {
        if (details.open) {
          syncGutter(details);
        }
      });
      if (details.open) {
        syncGutter(details);
      }
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
