(function () {
  var GA_ID = 'G-1NBLPW5BPL';
  var META_PIXEL_ID = '1172358275339216';
  var LINKEDIN_PARTNER_ID = '11511801';
  var CONSENT_KEY = 'cmonitor_cookie_consent';
  var pixelsLoaded = false;

  function safeGet(key) {
    try {
      return window.localStorage.getItem(key);
    } catch (_) {
      return null;
    }
  }

  function safeSet(key, value) {
    try {
      window.localStorage.setItem(key, value);
    } catch (_) {
      // storage indisponível
    }
  }

  function loadPixels() {
    if (pixelsLoaded) return;
    pixelsLoaded = true;

    // 1. Google Analytics 4
    if (GA_ID) {
      window.dataLayer = window.dataLayer || [];
      window.gtag = function () {
        window.dataLayer.push(arguments);
      };
      window.gtag('js', new Date());
      window.gtag('config', GA_ID, { anonymize_ip: true });
      var gaScript = document.createElement('script');
      gaScript.async = true;
      gaScript.src = 'https://www.googletagmanager.com/gtag/js?id=' + encodeURIComponent(GA_ID);
      document.head.appendChild(gaScript);
    }

    // 2. Meta Pixel
    if (META_PIXEL_ID) {
      if (!window.fbq) {
        var n = (window.fbq = function () {
          n.callMethod ? n.callMethod.apply(n, arguments) : n.queue.push(arguments);
        });
        if (!window._fbq) window._fbq = n;
        n.push = n;
        n.loaded = true;
        n.version = '2.0';
        n.queue = [];
        var fbScript = document.createElement('script');
        fbScript.async = true;
        fbScript.src = 'https://connect.facebook.net/en_US/fbevents.js';
        document.head.appendChild(fbScript);
      }
      window.fbq('init', META_PIXEL_ID);
      window.fbq('track', 'PageView');
    }

    // 3. LinkedIn Insight Tag
    if (LINKEDIN_PARTNER_ID) {
      window._linkedin_data_partner_ids = window._linkedin_data_partner_ids || [];
      window._linkedin_data_partner_ids.push(LINKEDIN_PARTNER_ID);
      if (!window.lintrk) {
        window.lintrk = function (a, b) {
          window.lintrk.q.push([a, b]);
        };
        window.lintrk.q = [];
      }
      var liScript = document.createElement('script');
      liScript.async = true;
      liScript.src = 'https://snap.licdn.com/li.lms-analytics/insight.min.js';
      document.head.appendChild(liScript);
    }
  }

  function trackConversion(eventName, metaEvent, label) {
    if (typeof window.gtag === 'function') {
      window.gtag('event', eventName, {
        event_category: 'code_monitor',
        event_label: label || '',
      });
    }
    if (typeof window.fbq === 'function') {
      window.fbq('trackCustom', eventName, { label: label || '' });
      if (metaEvent) {
        window.fbq('track', metaEvent, { content_name: label || eventName });
      }
    }
  }

  function initConsent() {
    var saved = safeGet(CONSENT_KEY);
    if (saved === 'accepted') {
      loadPixels();
      return;
    }
    if (saved === 'rejected') {
      return;
    }

    var banner = document.getElementById('cookie-banner');
    if (!banner) return;
    banner.hidden = false;

    var acceptBtn = document.getElementById('cookie-accept');
    var rejectBtn = document.getElementById('cookie-reject');

    if (acceptBtn) {
      acceptBtn.addEventListener('click', function () {
        safeSet(CONSENT_KEY, 'accepted');
        banner.hidden = true;
        loadPixels();
      });
    }
    if (rejectBtn) {
      rejectBtn.addEventListener('click', function () {
        safeSet(CONSENT_KEY, 'rejected');
        banner.hidden = true;
      });
    }
  }

  function initEvents() {
    document.querySelectorAll('[data-track-event]').forEach(function (el) {
      el.addEventListener('click', function () {
        var ev = el.getAttribute('data-track-event') || 'cta_click';
        var meta = el.getAttribute('data-meta-event') || '';
        var label = el.getAttribute('data-track-label') || el.textContent.trim();
        trackConversion(ev, meta, label);
      });
    });
  }

  function initGitHubStats() {
    var starsEl = document.getElementById('cm-gh-stars');
    var downloadsEl = document.getElementById('cm-gh-downloads');
    if (!starsEl && !downloadsEl) return;
    if (typeof window.fetch !== 'function') return;

    var isPt = (document.documentElement.lang || '').toLowerCase().indexOf('pt') === 0;

    window
      .fetch('https://api.github.com/repos/codigocentral/code-monitor', {
        headers: { Accept: 'application/vnd.github+json' },
      })
      .then(function (r) {
        return r.ok ? r.json() : null;
      })
      .then(function (repo) {
        if (repo && typeof repo.stargazers_count === 'number' && starsEl) {
          var n = repo.stargazers_count;
          starsEl.textContent = isPt
            ? n + (n === 1 ? ' estrela' : ' estrelas')
            : n + (n === 1 ? ' star' : ' stars');
        }
      })
      .catch(function () {});

    window
      .fetch('https://api.github.com/repos/codigocentral/code-monitor/releases', {
        headers: { Accept: 'application/vnd.github+json' },
      })
      .then(function (r) {
        return r.ok ? r.json() : null;
      })
      .then(function (releases) {
        if (!Array.isArray(releases) || !downloadsEl) return;
        var total = 0;
        releases.forEach(function (rel) {
          if (Array.isArray(rel.assets)) {
            rel.assets.forEach(function (asset) {
              if (typeof asset.download_count === 'number') total += asset.download_count;
            });
          }
        });
        if (total > 0) {
          downloadsEl.textContent = total + ' downloads';
        }
      })
      .catch(function () {});
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', function () {
      initConsent();
      initEvents();
      initGitHubStats();
    });
  } else {
    initConsent();
    initEvents();
    initGitHubStats();
  }
})();
