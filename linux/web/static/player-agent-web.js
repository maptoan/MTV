// player-agent bản web: chỉ chạy trong hls.html cùng origin.
// Autoplay: agent sở hữu fallback — thử có tiếng, bị chặn (NotAllowedError)
// thì phát tắt tiếng + nút Bật tiếng trong iframe. Người dùng tự pause/mute
// thì thôi tự can thiệp. Báo trạng thái về SPA cha kèm gen.
(function () {
  var GEN = 0;
  try { GEN = Number(new URLSearchParams(location.search).get('gen') || 0); } catch (e) {}
  function video() { return document.getElementById('v'); }
  function post(m) { m.gen = GEN; try { window.parent.postMessage(m, location.origin); } catch (e) {} }
  function state() {
    var v = video(); if (!v) return;
    post({ mtv: 'state', time: v.currentTime || 0, duration: v.duration || 0, paused: v.paused, muted: !!v.muted });
  }
  var userControl = false, triedAudible = false, triedMuted = false, abortRetried = false, started = Date.now();
  function overlay(v) {
    if (document.getElementById('mtvUnmute')) return;
    var b = document.createElement('button');
    b.id = 'mtvUnmute'; b.type = 'button';
    b.textContent = '🔊 Bật tiếng';
    b.setAttribute('aria-label', 'Bật tiếng');
    b.style.cssText = 'position:fixed;left:14px;bottom:64px;z-index:99;min-height:48px;padding:10px 18px;' +
      'border-radius:999px;border:1px solid #fb923c;background:rgba(11,11,15,.88);color:#f5f2ec;' +
      'font:600 16px system-ui,sans-serif;cursor:pointer';
    b.onclick = function (e) {
      e.stopPropagation();
      v.muted = false; v.removeAttribute('muted');
      if (!v.volume) v.volume = 1;
      var p = v.play(); if (p && p.catch) p.catch(function () {});
      b.remove(); userControl = true; state();
    };
    document.body.appendChild(b);
  }
  function tryPlay(v, muted) {
    if (muted) { v.muted = true; v.setAttribute('muted', ''); }
    var p;
    try { p = v.play(); } catch (e) { onPlayErr(v, e); return; }
    if (p && p.catch) p.catch(function (e) { onPlayErr(v, e); });
    else setTimeout(function () { if (v.paused && !userControl && !muted) onPlayErr(v, { name: 'NotAllowedError' }); }, 600);
  }
  function onPlayErr(v, e) {
    if (userControl) return;
    var name = e && e.name;
    if (name === 'NotAllowedError' && !triedMuted) {
      triedMuted = true; tryPlay(v, true); overlay(v);
      post({ mtv: 'autoplay-muted' });
    } else if (name === 'AbortError' && !abortRetried) {
      abortRetried = true;
      v.addEventListener('canplay', function once() {
        v.removeEventListener('canplay', once);
        if (!userControl && v.paused) tryPlay(v, triedMuted);
      });
    }
    // NotSupportedError/lỗi nguồn: để cơ chế báo lỗi chuyển máy chủ xử lý.
  }
  function autoplayTick() {
    var v = video(); if (!v || userControl) return;
    if (!v.paused) return;
    if (Date.now() - started > 20000) return;
    if (v.readyState < 2) return;
    if (!triedAudible) { triedAudible = true; tryPlay(v, false); }
  }
  function hook() {
    var v = video(); if (!v || v.__mtvHooked) return;
    v.__mtvHooked = true;
    v.setAttribute('controls', '');
    v.setAttribute('playsinline', '');
    var sawPlaying = false;
    v.addEventListener('playing', function () { sawPlaying = true; state(); });
    v.addEventListener('pause', function () { if (sawPlaying) userControl = true; state(); });
    v.addEventListener('volumechange', function () {
      if (sawPlaying && !v.muted) { var b = document.getElementById('mtvUnmute'); if (b) b.remove(); }
      state();
    });
    ['timeupdate', 'play', 'seeked'].forEach(function (ev) { v.addEventListener(ev, state); });
    v.addEventListener('ended', function () { post({ mtv: 'ended' }); });
    if ('mediaSession' in navigator) {
      try {
        navigator.mediaSession.setActionHandler('play', function () { v.play(); });
        navigator.mediaSession.setActionHandler('pause', function () { v.pause(); });
        navigator.mediaSession.setActionHandler('seekbackward', function () { v.currentTime = Math.max(0, v.currentTime - 10); });
        navigator.mediaSession.setActionHandler('seekforward', function () { v.currentTime = v.currentTime + 10; });
      } catch (e) {}
    }
  }
  window.addEventListener('message', function (e) {
    if (e.origin !== location.origin) return;
    var m = e.data, v = video(); if (!m || !v) return;
    if (m.gen && GEN && m.gen !== GEN) return;
    if (m.mtv === 'cmd' && m.cmd === 'pip') {
      if (document.pictureInPictureElement) document.exitPictureInPicture().catch(function () {});
      else if (v.requestPictureInPicture) v.requestPictureInPicture().catch(function () {});
      else if (v.webkitSetPresentationMode) v.webkitSetPresentationMode('picture-in-picture');
    }
    if (m.mtv === 'cmd' && m.cmd === 'play') v.play();
    if (m.mtv === 'cmd' && m.cmd === 'pause') v.pause();
    if (m.mtv === 'cmd' && m.cmd === 'toggle') { userControl = true; if (v.paused) v.play(); else v.pause(); }
    if (m.mtv === 'cmd' && m.cmd === 'seek') v.currentTime = Math.max(0, v.currentTime + Number(m.val || 0));
    if (m.mtv === 'cmd' && m.cmd === 'rate') v.playbackRate = Number(m.val || 1);
    if (m.mtv === 'cmd' && m.cmd === 'mute') v.muted = !v.muted;
    if (m.mtv === 'cmd' && m.cmd === 'fit') v.style.objectFit = m.val === 'cover' ? 'cover' : 'contain';
    if (m.mtv === 'cmd' && m.cmd === 'quality' && window.__chimtoQuality) { try { window.__chimtoQuality(Number(m.val || 0)); } catch (e) {} }
    if (m.mtv === 'cmd' && m.cmd === 'sub' && window.__chimtoSub) { try { window.__chimtoSub(Number(m.val)); } catch (e) {} }
    if (m.mtv === 'cmd' && m.cmd === 'subDelay' && window.__chimtoSubDelay) { try { window.__chimtoSubDelay(Number(m.val || 0)); } catch (e) {} }
  });
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', hook);
  else hook();
  setInterval(hook, 1000);
  setInterval(autoplayTick, 250);
  setInterval(function () {
    if (window.__chimtoLevels) {
      try { var lv = JSON.parse(window.__chimtoLevels()); post({ mtv: 'levels', levels: lv.levels, now: lv.now }); } catch (e) {}
    }
  }, 3000);
  var errSent = false;
  setInterval(function () {
    if (errSent || !window.__chimtoErr) return;
    var v = video();
    if (v && v.currentTime > 3) return;
    errSent = true;
    post({ mtv: 'error', detail: String(window.__chimtoErr) });
  }, 1000);
})();
