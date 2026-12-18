// player-agent bản web: chỉ chạy trong hls.html cùng origin.
// Giữ MediaSession + PiP; báo trạng thái về SPA cha qua postMessage cùng origin.
// Bỏ dead-code JW Player / tự bấm restart của bản native (không chạm được iframe cross-origin).
(function () {
  function video() { return document.getElementById('v'); }
  function state() {
    var v = video(); if (!v) return;
    try {
      window.parent.postMessage({ mtv: 'state', time: v.currentTime || 0, duration: v.duration || 0, paused: v.paused }, location.origin);
    } catch (e) {}
  }
  function hook() {
    var v = video(); if (!v || v.__mtvHooked) return;
    v.__mtvHooked = true;
    v.setAttribute('controls', '');
    ['timeupdate', 'pause', 'play', 'seeked'].forEach(function (ev) { v.addEventListener(ev, state); });
    v.addEventListener('ended', function () {
      try { window.parent.postMessage({ mtv: 'ended' }, location.origin); } catch (e) {}
    });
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
    if (m.mtv === 'cmd' && m.cmd === 'pip') {
      if (document.pictureInPictureElement) document.exitPictureInPicture().catch(function () {});
      else if (v.requestPictureInPicture) v.requestPictureInPicture().catch(function () {});
      else if (v.webkitSetPresentationMode) v.webkitSetPresentationMode('picture-in-picture');
    }
    if (m.mtv === 'cmd' && m.cmd === 'play') v.play();
    if (m.mtv === 'cmd' && m.cmd === 'pause') v.pause();
  });
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', hook);
  else hook();
  setInterval(hook, 1000);
  // Báo lỗi phát hẳn về SPA cha để tự chuyển máy chủ phát khác.
  var errSent = false;
  setInterval(function () {
    if (errSent || !window.__chimtoErr) return;
    var v = video();
    if (v && v.currentTime > 3) return; // đang xem được thì không chuyển
    errSent = true;
    try {
      window.parent.postMessage({ mtv: 'error', detail: String(window.__chimtoErr) }, location.origin);
    } catch (e) {}
  }, 1000);
})();
