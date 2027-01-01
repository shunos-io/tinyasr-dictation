(function () {
  var STEP_DURATION_MS = 3200;

  var STEP_META = [
    {
      step: 1,
      mic: '○ マイク待機（消灯）',
      keyState: '待機',
      clip: 'クリップボード: "old text"',
      caption: '1. 起動: 引数解析・アクセシビリティ権限確認・モデル常駐ロード後、CGEventTap の待機ループへ入ります。マイクはまだ開いていません。',
      links: [
        { label: 'src/main.rs#L102-L191', key: 'main-args' },
        { label: 'src/main.rs#L277-L302', key: 'main-init' },
        { label: 'src/main.rs#L304-L458', key: 'main-loop' }
      ]
    },
    {
      step: 2,
      mic: '● 録音中（ランプ点灯）',
      keyState: '押下中',
      clip: 'クリップボード: "old text"',
      caption: '2. Fn 押下: listen-only の CGEventTap が keycode 63 + SecondaryFn（他修飾キーなし）を検知し、cpal でマイクストリームを開きます。',
      links: [
        { label: 'src/macos.rs#L172-L214', key: 'macos-tap' },
        { label: 'src/audio.rs#L61-L74', key: 'audio-start' }
      ]
    },
    {
      step: 3,
      mic: '● 録音中（ランプ点灯）',
      keyState: '長押し',
      clip: 'クリップボード: "old text"',
      caption: '3. 英語発話: f32 / i16 / u16 の入力フレームをモノラル平均化し、共有バッファ Arc<Mutex<Vec<f32>>> へ蓄積します。',
      links: [
        { label: 'src/audio.rs#L101-L178', key: 'audio-capture' }
      ]
    },
    {
      step: 4,
      mic: '○ マイク終了（消灯）',
      keyState: '離した',
      clip: 'クリップボード: "old text"',
      caption: '4. Fn 離す: cpal::Stream を即 drop() してマイクを閉じ、バッファを取り出して線形リサンプリングで 16kHz mono へ変換します。',
      links: [
        { label: 'src/audio.rs#L32-L40', key: 'audio-stop-api' },
        { label: 'src/audio.rs#L75-L91', key: 'audio-stop' },
        { label: 'src/audio.rs#L181-L205', key: 'audio-resample' }
      ]
    },
    {
      step: 5,
      mic: '○ マイク待機（消灯）',
      keyState: '待機',
      clip: '一時退避 → 復元: "old text"',
      caption: '5. 認識・自動貼付: --min-ms 以上なら tinyasr で推論し、pbpaste 退避 → pbcopy → Cmd+V 送信 → 待ち時間後に元の内容を復元します。',
      links: [
        { label: 'src/main.rs#L406-L444', key: 'main-asr' },
        { label: 'src/macos.rs#L498-L518', key: 'macos-paste' }
      ]
    },
    {
      step: 6,
      mic: '○ 停止（消灯）',
      keyState: '終了',
      clip: 'クリップボード: "old text"',
      caption: '6. 終了: Ctrl+C（SIGINT）で終了します。通常終了して AudioRecorder が破棄されるときは Drop で Shutdown を送信します。',
      links: [
        { label: 'src/audio.rs#L43-L47', key: 'audio-drop' }
      ]
    }
  ];

  function initDemo(root) {
    var baseHref = root.getAttribute('data-source-base') || '../../../';
    var stepBtns = Array.prototype.slice.call(root.querySelectorAll('[data-fd-go]'));
    var logLines = Array.prototype.slice.call(root.querySelectorAll('[data-min-step]'));
    var prevBtn = root.querySelector('[data-fd-prev]');
    var toggleBtn = root.querySelector('[data-fd-toggle]');
    var nextBtn = root.querySelector('[data-fd-next]');
    var micLabel = root.querySelector('[data-fd-mic]');
    var keyState = root.querySelector('[data-fd-key-state]');
    var clipLabel = root.querySelector('[data-fd-clip]');
    var captionEl = root.querySelector('[data-fd-caption]');
    var linksEl = root.querySelector('[data-fd-links]');

    var reduceMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    var currentStep = 1;
    var isPlaying = !reduceMotion;
    var timerId = null;

    function buildHref(label) {
      return baseHref + label;
    }

    function render(step) {
      currentStep = step;
      var meta = STEP_META[step - 1];
      root.setAttribute('data-step', String(step));
      root.setAttribute('data-playing', isPlaying ? 'true' : 'false');

      stepBtns.forEach(function (btn) {
        var n = Number(btn.getAttribute('data-fd-go'));
        if (n === step) {
          btn.setAttribute('aria-current', 'step');
        } else {
          btn.removeAttribute('aria-current');
        }
      });

      logLines.forEach(function (el) {
        var minS = Number(el.getAttribute('data-min-step'));
        el.setAttribute('data-visible', step >= minS ? 'true' : 'false');
      });

      if (micLabel) micLabel.textContent = meta.mic;
      if (keyState) keyState.textContent = meta.keyState;
      if (clipLabel) clipLabel.textContent = meta.clip;
      if (captionEl) captionEl.textContent = meta.caption;

      if (linksEl) {
        linksEl.textContent = '';
        meta.links.forEach(function (item) {
          var a = document.createElement('a');
          a.href = buildHref(item.label);
          a.textContent = item.label;
          linksEl.appendChild(a);
        });
      }

      if (toggleBtn) {
        toggleBtn.textContent = isPlaying ? '一時停止' : '再生';
      }
    }

    function stopTimer() {
      if (timerId !== null) {
        window.clearInterval(timerId);
        timerId = null;
      }
    }

    function startTimer() {
      stopTimer();
      timerId = window.setInterval(function () {
        render(currentStep >= STEP_META.length ? 1 : currentStep + 1);
      }, STEP_DURATION_MS);
    }

    function pause() {
      isPlaying = false;
      stopTimer();
      render(currentStep);
    }

    function play() {
      isPlaying = true;
      render(currentStep);
      startTimer();
    }

    if (prevBtn) {
      prevBtn.addEventListener('click', function () {
        isPlaying = false;
        stopTimer();
        render(currentStep <= 1 ? STEP_META.length : currentStep - 1);
      });
    }

    if (nextBtn) {
      nextBtn.addEventListener('click', function () {
        isPlaying = false;
        stopTimer();
        render(currentStep >= STEP_META.length ? 1 : currentStep + 1);
      });
    }

    if (toggleBtn) {
      toggleBtn.addEventListener('click', function () {
        if (isPlaying) {
          pause();
        } else {
          play();
        }
      });
    }

    stepBtns.forEach(function (btn) {
      btn.addEventListener('click', function () {
        var n = Number(btn.getAttribute('data-fd-go'));
        isPlaying = false;
        stopTimer();
        render(n);
      });
    });

    if (window.matchMedia) {
      var mq = window.matchMedia('(prefers-reduced-motion: reduce)');
      var onMq = function (ev) {
        if (ev.matches && isPlaying) {
          pause();
        }
      };
      if (mq.addEventListener) {
        mq.addEventListener('change', onMq);
      }
    }

    render(1);
    if (isPlaying) {
      startTimer();
    }
  }

  function boot() {
    var demos = document.querySelectorAll('[data-flow-demo]');
    demos.forEach(initDemo);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
