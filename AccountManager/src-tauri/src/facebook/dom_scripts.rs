macro_rules! common_dom_helpers_js {
    () => {
        r##"
  const MSG_SELECTOR = '[data-ad-preview="message"], [data-ad-comet-preview="message"], [data-ad-rendering-role="story_message"]';

  const getFeedContainers = (requireContent) => {
    const feed = document.querySelector('div[role="feed"]');
    if (feed) {
      const children = Array.from(feed.children);
      return requireContent
        ? children.filter(el => !!(el.querySelector(MSG_SELECTOR) || el.querySelector('h2, h3, h4')))
        : children;
    }
    return Array.from(document.querySelectorAll('div[role="article"]'))
      .filter(art => !(art.parentElement && art.parentElement.closest('div[role="article"]')));
  };

  const isInComment = (node, root) => {
    if (node.closest('form') || node.closest('ul')) return true;
    const art = node.closest('div[role="article"]');
    if (!art || art === root) return false;
    if (art.parentElement && art.parentElement.closest('div[role="article"]')) return true;
    const label = (art.getAttribute('aria-label') || '').toLowerCase();
    if (
      label.includes('bình luận') ||
      label.includes('comment') ||
      label.includes('phản hồi') ||
      label.includes('reply')
    ) {
      return true;
    }
    const msgEl = root.querySelector(MSG_SELECTOR);
    if (msgEl && !art.contains(msgEl)) return true;
    return false;
  };

  const normalizeBtnText = (el) => {
    return (el.textContent || el.innerText || '')
      .replace(/[\u034f\u200b\u200c\u200d\ufeff\u00a0]/g, ' ')
      .replace(/^[\s…\.]+|[\s…\.]+$/g, '')
      .replace(/\s+/g, ' ')
      .trim()
      .toLowerCase();
  };
"##
    };
}

pub const EXPAND_SEE_MORE_JS: &str = concat!(
    r##"
(async () => {
  const sleep = (ms) => new Promise(r => setTimeout(r, ms));
"##,
    common_dom_helpers_js!(),
    r##"
  const containers = getFeedContainers(false);

  const origY = window.scrollY;
  let clicked = 0;

  for (const el of containers) {
    const buttons = Array.from(
      el.querySelectorAll('div[role="button"], span[role="button"], a[role="button"], button')
    );
    for (const btn of buttons) {
      if (isInComment(btn, el)) continue;
      if (btn.tagName === 'A') {
        const href = (btn.getAttribute('href') || '').trim();
        if (href && href !== '#' && !href.startsWith('javascript:')) continue;
      }
      const txt = normalizeBtnText(btn);
      if (txt === 'xem thêm' || txt === 'see more') {
        const r = btn.getBoundingClientRect();
        if (r.width === 0 && r.height === 0) continue;
        try {
          btn.scrollIntoView({ behavior: 'instant', block: 'center' });
          await sleep(60);
          btn.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, cancelable: true, view: window }));
          btn.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true, view: window }));
          btn.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, cancelable: true, view: window }));
          btn.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, cancelable: true, view: window }));
          btn.click();
          clicked++;
          await sleep(100);
        } catch (_) {}
      }
    }
  }

  if (clicked > 0) {
    window.scrollTo({ top: origY, behavior: 'instant' });
  }
  return clicked;
})()
"##
);

pub const PREPARE_NEXT_UNHYDRATED_LINK_JS: &str = concat!(
    r##"
(() => {
"##,
    common_dom_helpers_js!(),
    r##"
  const containers = getFeedContainers(true);

  const hasHydratedPostUrl = (el) => {
    if (el.dataset && el.dataset.cmResolvedUrl) return true;
    const links = Array.from(el.querySelectorAll('a[href]'));
    for (const a of links) {
      const h = (a.getAttribute('href') || '').trim();
      if (
        /\/(?:posts|permalink)\/(?:\d+|pfbid[A-Za-z0-9]+)/i.test(h) ||
        /[?&](?:story_fbid=|set=gm\.|set=pcb\.|multi_permalinks=)/i.test(h) ||
        /\/(?:videos|watch\/?\?v=|reel|commerce\/listing|marketplace\/item|events)\/\d+/i.test(h) ||
        /\/share\/[prv]\/[A-Za-z0-9_-]+/i.test(h)
      ) {
        return true;
      }
    }
    return false;
  };

  const curRound = String(window.__cmHoverRound || 0);

  const getCandidateLinks = (el) => {
    const raw = Array.from(el.querySelectorAll('a[href], a[role="link"]'))
      .filter(a => !isInComment(a, el))
      .slice(0, 14)
      .filter(a => {
        if (a.dataset.cmHoverRound === curRound) return false;
        const tries = Number(a.dataset.cmHoverTries || '0');
        if (tries >= 3) return false;
        const rawHref = (a.getAttribute('href') || '').trim();
        return !rawHref || rawHref === '#' || rawHref.startsWith('?');
      });
    // Ưu tiên link thời gian (có aria-labelledby / aria-describedby / aria-label) lên trước
    raw.sort((a, b) => {
      const score = (node) =>
        (node.getAttribute('aria-labelledby') || node.getAttribute('aria-describedby') ? 2 : 0) +
        (node.getAttribute('aria-label') ? 1 : 0);
      return score(b) - score(a);
    });
    return raw;
  };

  // Lượt 1: Hover các link đang hiển thị rõ trong viewport (không cần cuộn)
  for (const el of containers) {
    if (hasHydratedPostUrl(el)) continue;
    for (const a of getCandidateLinks(el)) {
      const r = a.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) continue;
      if (r.top < 56 || r.bottom > window.innerHeight - 6) continue;
      const cx = r.left + r.width / 2;
      const cy = r.top + r.height / 2;
      const hit = document.elementFromPoint(cx, cy);
      if (!hit || (!a.contains(hit) && !hit.contains(a))) continue;
      a.dataset.cmHoverRound = curRound;
      a.dataset.cmHoverTries = String(Number(a.dataset.cmHoverTries || '0') + 1);
      return { x: cx, y: cy, scrolled: false };
    }
  }

  // Lượt 2: Nếu bài đang nằm trên màn hình nhưng header bị thanh top bar che hoặc vừa khuất mép dưới,
  // dịch nhẹ viewport để đưa link giờ đăng vào vùng hover rồi trả lại vị trí cuộn sau.
  for (const el of containers) {
    if (hasHydratedPostUrl(el)) continue;
    const elRect = el.getBoundingClientRect();
    if (elRect.bottom <= 80 || elRect.top >= window.innerHeight - 30) continue;
    for (const a of getCandidateLinks(el)) {
      const r = a.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) continue;
      const slightlyAbove = r.top < 56 && r.top > -450;
      const slightlyBelow = r.bottom > window.innerHeight - 6 && r.top < window.innerHeight + 120;
      if (!slightlyAbove && !slightlyBelow) continue;
      window.scrollBy({ top: r.top - 150, behavior: 'instant' });
      const r2 = a.getBoundingClientRect();
      if (r2.width === 0 || r2.height === 0 || r2.top < 56 || r2.bottom > window.innerHeight - 6) continue;
      const cx = r2.left + r2.width / 2;
      const cy = r2.top + r2.height / 2;
      const hit = document.elementFromPoint(cx, cy);
      if (!hit || (!a.contains(hit) && !hit.contains(a))) continue;
      a.dataset.cmHoverRound = curRound;
      a.dataset.cmHoverTries = String(Number(a.dataset.cmHoverTries || '0') + 1);
      return { x: cx, y: cy, scrolled: true };
    }
  }
  return null;
})()
"##
);

pub const EXTRACT_POSTS_JS: &str = concat!(
    r##"
(async () => {
  const sleep = (ms) => new Promise(r => setTimeout(r, ms));
"##,
    common_dom_helpers_js!(),
    r##"
  const containers = getFeedContainers(true);

  const TOGGLE_LABELS = new Set([
    'xem thêm',
    'see more',
    'ẩn bớt',
    'see less',
    'xem bản dịch',
    'see translation',
    'xem bản gốc',
    'see original'
  ]);

  const stripTrailingToggleText = (text) => {
    return (text || '')
      .replace(/[\u034f\u200b\u200c\u200d\ufeff]/g, '')
      .replace(/(?:[\s\u00a0]*(?:…|\.{2,})?[\s\u00a0]*(?:xem\s+thêm|see\s+more|ẩn\s+bớt|see\s+less|xem\s+bản\s+dịch|see\s+translation|xem\s+bản\s+gốc|see\s+original)[\s\u00a0…]*)+$/gi, '')
      .trim();
  };

  const readCleanInnerText = (node) => {
    const hidden = [];
    const btns = node.querySelectorAll('div[role="button"], span[role="button"], a[role="button"], button');
    for (const b of btns) {
      const t = normalizeBtnText(b);
      if (TOGGLE_LABELS.has(t)) {
        hidden.push([b, b.style.display]);
        b.style.display = 'none';
      }
    }
    let text = '';
    try {
      text = (node.innerText || '').trim();
    } finally {
      for (const [b, prev] of hidden) {
        b.style.display = prev;
      }
    }
    return stripTrailingToggleText(text);
  };

  const groupBaseMatch = (window.location.href || '').match(/^(https:\/\/(?:www\.|m\.)?facebook\.com\/groups\/[^/?#]+)/i);
  const groupBase = groupBaseMatch ? groupBaseMatch[1] : '';
  const timeRegex = /(\d+\s*(giây|phút|giờ|tiếng|ngày|tuần|tháng|thg|năm|secs?|mins?|minutes?|hrs?|hours?|days?|weeks?|months?|years?)|\b\d+\s*(s|m|h|d|w)\b|hôm qua|yesterday|vừa xong|just now|lúc\s+\d|\d{1,2}\s+(tháng|thg)\s+\d{1,2}|(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\s+\d{1,2})/i;

  const normalizePostUrl = (rawHref) => {
    if (!rawHref || typeof rawHref !== 'string') return '';
    let href = rawHref.trim();
    if (!href || href === '#' || href.startsWith('javascript:')) return '';
    if (href.startsWith('/')) href = 'https://www.facebook.com' + href;

    const groupPostMatch = href.match(/^(https:\/\/(?:www\.|m\.)?facebook\.com\/groups\/[^/?#]+\/(?:posts|permalink)\/(?:\d+|pfbid[A-Za-z0-9]+))/i);
    if (groupPostMatch) {
      return groupPostMatch[1] + '/';
    }

    if (href.includes('/posts/') || href.includes('/permalink/') || href.includes('story_fbid=')) {
      try {
        const u = new URL(href);
        if (u.pathname.includes('/permalink.php')) {
          const sf = u.searchParams.get('story_fbid');
          const id = u.searchParams.get('id');
          if (sf && id) return `https://www.facebook.com/permalink.php?story_fbid=${sf}&id=${id}`;
        }
        return `${u.origin}${u.pathname}`.replace(/\/?$/, '/');
      } catch (_) {
        return href.split('?comment_id=')[0].split('&comment_id=')[0].split('?__cft__')[0].split('&__cft__')[0];
      }
    }

    if (groupBase) {
      const gmMatch = href.match(/[?&](?:set=gm\.|set=pcb\.|multi_permalinks=)(\d+)/i);
      if (gmMatch) {
        return `${groupBase}/posts/${gmMatch[1]}/`;
      }
    }

    const mediaMatch = href.match(/^(https:\/\/(?:www\.|m\.)?facebook\.com\/(?:[^/?#]+\/videos|watch\/?\?v=|reel|commerce\/listing|marketplace\/item|events)\/\d+|https:\/\/(?:www\.|m\.)?facebook\.com\/groups\/[^/?#]+\/commerce\/listing\/\d+|https:\/\/(?:www\.|m\.)?facebook\.com\/share\/[prv]\/[A-Za-z0-9_-]+)/i);
    if (mediaMatch) {
      return mediaMatch[1];
    }

    return '';
  };

  const normalizeFallbackMediaUrl = (rawHref) => {
    if (!rawHref || typeof rawHref !== 'string') return '';
    let href = rawHref.trim();
    if (!href || href === '#' || href.startsWith('javascript:')) return '';
    if (href.startsWith('/')) href = 'https://www.facebook.com' + href;
    const photoMatch = href.match(/^https:\/\/(?:www\.|m\.)?facebook\.com\/photo\/?\?[^#]*\bfbid=(\d+)/i);
    if (photoMatch) {
      return `https://www.facebook.com/photo/?fbid=${photoMatch[1]}`;
    }
    return '';
  };

  let hoveredAny = false;
  for (const el of containers) {
    if (el.dataset && el.dataset.cmResolvedUrl) continue;
    const headerLinks = Array.from(el.querySelectorAll('a[href="#"], a[role="link"]'))
      .filter(a => !isInComment(a, el))
      .slice(0, 8);
    for (const a of headerLinks) {
      const rawHref = (a.getAttribute('href') || '').trim();
      if (!rawHref || rawHref === '#' || rawHref.startsWith('?')) {
        try {
          a.dispatchEvent(new PointerEvent('pointerover', { bubbles: true, cancelable: true, view: window }));
          a.dispatchEvent(new PointerEvent('pointerenter', { bubbles: false, cancelable: true, view: window }));
          a.dispatchEvent(new MouseEvent('mouseover', { bubbles: true, cancelable: true, view: window }));
          a.dispatchEvent(new MouseEvent('mouseenter', { bubbles: false, cancelable: true, view: window }));
          a.dispatchEvent(new FocusEvent('focus', { bubbles: false }));
          hoveredAny = true;
        } catch (_) {}
      }
    }
  }
  if (hoveredAny) {
    await sleep(160);
  }

  const extractFromReactFiber = (root) => {
    let foundUrl = '';
    let foundPostId = '';
    let foundCreationTime = 0;

    try {
      const getFiber = (dom) => {
        if (!dom) return null;
        const keys = Object.keys(dom);
        // Luôn ưu tiên __reactFiber$ để có thể leo ngược lên component cha (CometFeedStory / FeedUnit)
        const fiberKey = keys.find(k => k.startsWith('__reactFiber$'));
        if (fiberKey) return dom[fiberKey];
        const propsKey = keys.find(k => k.startsWith('__reactProps$'));
        return propsKey ? dom[propsKey] : null;
      };

      const SKIP_KEYS = new Set([
        'children', '_owner', 'stateNode', 'return', 'sibling', 'alternate', 'child',
        'style', 'xstyle', 'ref', '$$typeof', '_store', 'environment', 'relay',
        '__fragments', '__fragmentOwner', 'variables', 'getModuleIfRequired',
        'context', 'memoizedState', 'dependencies', 'updateQueue'
      ]);
      const PRIORITY_KEYS = [
        'story', 'node', 'feedUnit', 'comet_sections', 'context_layout',
        'header', 'metadata', 'content', 'feedback', 'post', 'item', 'data', 'props'
      ];

      const visited = new WeakSet();
      let totalBudget = 2400;

      const scanObj = (obj, depth, localBudget) => {
        if (!obj || typeof obj !== 'object' || depth > 7 || totalBudget <= 0 || localBudget.left <= 0) return;
        if (obj instanceof Node || obj instanceof Window) return;
        if (visited.has(obj)) return;
        visited.add(obj);
        totalBudget--;
        localBudget.left--;

        if (Array.isArray(obj)) {
          for (let i = 0; i < Math.min(obj.length, 15); i++) {
            scanObj(obj[i], depth + 1, localBudget);
            if ((foundUrl || foundPostId) && foundCreationTime) return;
          }
          return;
        }

        if (!foundUrl) {
          for (const k of ['permalink_url', 'wwwURL', 'url', 'href', 'storyURL']) {
            let v;
            try { v = obj[k]; } catch (_) { continue; }
            if (typeof v === 'string' && v.length > 10) {
              const norm = normalizePostUrl(v);
              if (norm) {
                foundUrl = norm;
                break;
              }
            }
          }
        }

        if (!foundPostId) {
          for (const k of ['post_id', 'top_level_post_id', 'mf_story_key', 'subscription_target_id', 'legacy_fbid', 'story_fbid']) {
            let v;
            try { v = obj[k]; } catch (_) { continue; }
            if (typeof v === 'string' || typeof v === 'number') {
              const sv = String(v).trim();
              if (/^(?:\d{8,22}|pfbid[A-Za-z0-9]{10,})$/.test(sv)) {
                foundPostId = sv;
                break;
              }
            }
          }
        }

        if (!foundCreationTime) {
          let ct;
          try { ct = obj.creation_time; } catch (_) {}
          if (typeof ct === 'number' && ct > 1400000000 && ct < 2200000000) {
            foundCreationTime = ct;
          }
        }

        if (foundUrl && foundCreationTime) return;

        let keys;
        try { keys = Object.keys(obj); } catch (_) { return; }

        // Quét các nhánh dữ liệu quan trọng trước để không bị các field layout ăn hết budget
        for (const pk of PRIORITY_KEYS) {
          if (pk in obj && !SKIP_KEYS.has(pk)) {
            let v;
            try { v = obj[pk]; } catch (_) { continue; }
            if (v && typeof v === 'object') {
              scanObj(v, depth + 1, localBudget);
              if (foundUrl && foundCreationTime) return;
            }
          }
        }

        for (const k of keys) {
          if (SKIP_KEYS.has(k) || PRIORITY_KEYS.includes(k)) continue;
          let v;
          try { v = obj[k]; } catch (_) { continue; }
          if (v && typeof v === 'object') {
            scanObj(v, depth + 1, localBudget);
            if (foundUrl && foundCreationTime) return;
          }
        }
      };

      const seeds = [];
      const msgNode = root.querySelector('[data-ad-preview="message"], [data-ad-comet-preview="message"], [data-ad-rendering-role="story_message"]');
      if (msgNode) seeds.push(msgNode);
      const headingNode = root.querySelector('h2, h3, h4');
      if (headingNode) seeds.push(headingNode);
      const firstLinks = Array.from(root.querySelectorAll('a[role="link"], a[href]'))
        .filter(a => !isInComment(a, root))
        .slice(0, 6);
      seeds.push(...firstLinks);
      if (root.firstElementChild) seeds.push(root.firstElementChild);
      seeds.push(root);

      for (const dom of seeds) {
        let fiber = getFiber(dom);
        if (!fiber) continue;
        if (!('memoizedProps' in fiber) && !('return' in fiber)) {
          scanObj(fiber, 0, { left: 100 });
        } else {
          let steps = 0;
          while (fiber && steps < 65 && totalBudget > 0) {
            if (fiber.memoizedProps) {
              scanObj(fiber.memoizedProps, 0, { left: 90 });
            }
            if (foundUrl && foundCreationTime) break;
            fiber = fiber.return;
            steps++;
          }
        }
        if (foundUrl && foundCreationTime) break;
      }

      if (!foundUrl && foundPostId) {
        foundUrl = groupBase
          ? `${groupBase}/posts/${foundPostId}/`
          : `https://www.facebook.com/${foundPostId}`;
      }
    } catch (_) {}

    return { url: foundUrl, creationTime: foundCreationTime };
  };

  const formatUnixTime = (sec) => {
    if (!sec || sec <= 0) return '';
    const d = new Date(sec * 1000);
    const dd = d.getDate();
    const mm = d.getMonth() + 1;
    const yyyy = d.getFullYear();
    const hh = String(d.getHours()).padStart(2, '0');
    const min = String(d.getMinutes()).padStart(2, '0');
    return `${dd} tháng ${mm}, ${yyyy} lúc ${hh}:${min}`;
  };

  const decodeObfuscatedSpans = (containerEl) => {
    const rectA = containerEl.getBoundingClientRect();
    if (rectA.width === 0 || rectA.height === 0) return '';
    const leafSpans = Array.from(containerEl.querySelectorAll('span')).filter(s => s.children.length === 0);
    if (leafSpans.length < 2 || leafSpans.length > 250) return '';

    const inBox = [];
    for (const s of leafSpans) {
      const cs = getComputedStyle(s);
      if (cs.display === 'none' || cs.visibility === 'hidden' || cs.opacity === '0' || parseFloat(cs.fontSize) <= 0) {
        continue;
      }
      const r = s.getBoundingClientRect();
      if (
        r.width > 0 &&
        r.height > 0 &&
        r.top >= rectA.top - 4 &&
        r.bottom <= rectA.bottom + 4 &&
        r.left >= rectA.left - 4 &&
        r.right <= rectA.right + 4
      ) {
        const ch = (s.textContent || '').replace(/[\u034f\u200b\u200c\u200d\ufeff]/g, '');
        if (ch.length > 0 && ch.length <= 15) {
          inBox.push({ left: r.left, ch });
        }
      }
    }
    if (inBox.length < 2) return '';
    inBox.sort((x, y) => x.left - y.left);
    return inBox.map(c => c.ch).join('').replace(/\s+/g, ' ').trim();
  };

  const exactDateTimeRegex = /(\d{1,2}\s*(?:tháng|thg|\/)\s*\d{1,2}(?:(?:\s*,?\s*|\s+năm\s+|\/)\d{4})?\s+lúc\s+\d{1,2}[:h]\d{2}|(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\s+\d{1,2}(?:\s*,?\s*\d{4})?\s+at\s+\d{1,2}:\d{2})/i;

  const extractVisibleTime = (root) => {
    const cleanText = (s) => (s || '').replace(/[\u034f\u200b\u200c\u200d\ufeff]/g, '').replace(/\s+/g, ' ').trim();
    const candidates = [];

    const headerLinks = Array.from(root.querySelectorAll('a[href], a[role="link"]'))
      .filter(a => !isInComment(a, root));

    // 1. Ưu tiên cao nhất: đọc thời gian chính xác từ aria-labelledby / aria-describedby (vd: "Thứ Hai, 30 Tháng 11, 2026 lúc 08:45")
    for (const a of headerLinks) {
      const refIds = `${a.getAttribute('aria-labelledby') || ''} ${a.getAttribute('aria-describedby') || ''}`
        .trim()
        .split(/\s+/)
        .filter(Boolean);
      for (const id of refIds) {
        const refEl = document.getElementById(id);
        if (!refEl) continue;
        const txt = cleanText(refEl.textContent);
        if (txt && txt.length <= 90) {
          if (exactDateTimeRegex.test(txt)) return txt;
          if (timeRegex.test(txt)) candidates.push(txt);
        }
      }
      const aria = cleanText(a.getAttribute('aria-label'));
      if (aria && aria.length <= 90) {
        if (exactDateTimeRegex.test(aria)) return aria;
        if (timeRegex.test(aria)) candidates.push(aria);
      }
    }

    // 2. Đọc các thẻ ẩn aria-hidden="true" bên trong khung bài viết (vd: "Thứ Hai, 30 Tháng 11, 2026 lúc 08:45" hoặc "khoảng 1 giờ trước")
    const hiddenNodes = Array.from(root.querySelectorAll('div[aria-hidden="true"], span[aria-hidden="true"]'))
      .filter(n => !isInComment(n, root) && !n.closest('[data-ad-preview="message"]') && !n.closest('[data-ad-comet-preview="message"]') && !n.closest('[data-ad-rendering-role="story_message"]'));
    for (const n of hiddenNodes) {
      const txt = cleanText(n.textContent);
      if (!txt || txt.length > 90) continue;
      if (exactDateTimeRegex.test(txt)) return txt;
      if (timeRegex.test(txt)) candidates.push(txt);
    }

    // 3. Nếu đã có thời gian tương đối từ aria-hidden / aria-label (vd: "khoảng 1 giờ trước") thì dùng luôn
    if (candidates.length > 0) {
      return candidates[0];
    }

    // 4. Fallback: giải mã span bị trộn ký tự trong thẻ <a> hoặc <span>
    for (const a of headerLinks) {
      const decoded = decodeObfuscatedSpans(a);
      if (decoded && decoded.length <= 45 && timeRegex.test(decoded)) {
        return decoded;
      }
      const plain = cleanText(a.innerText);
      if (plain && plain.length <= 35 && timeRegex.test(plain)) {
        return plain;
      }
    }

    const spanGroups = Array.from(root.querySelectorAll('span[id], span[dir="auto"]'))
      .filter(sp => !isInComment(sp, root) && !sp.closest('[data-ad-preview="message"]') && !sp.closest('[data-ad-comet-preview="message"]'));
    for (const sp of spanGroups) {
      const decoded = decodeObfuscatedSpans(sp);
      if (decoded && decoded.length <= 45 && timeRegex.test(decoded)) {
        return decoded;
      }
    }

    const abbr = root.querySelector('abbr[title]');
    if (abbr) return cleanText(abbr.getAttribute('title'));
    return '';
  };

  const results = [];

  for (const el of containers) {
    let content = '';
    const msgEl = el.querySelector('[data-ad-preview="message"], [data-ad-comet-preview="message"], [data-ad-rendering-role="story_message"]');
    if (msgEl && !isInComment(msgEl, el)) {
      content = readCleanInnerText(msgEl);
    } else {
      const blocks = Array.from(el.querySelectorAll('div[dir="auto"]'))
        .filter(d => !isInComment(d, el))
        .map(d => readCleanInnerText(d))
        .filter(t => t.length >= 12);
      if (blocks.length > 0) {
        content = [...new Set(blocks)].join('\n');
      }
    }
    content = stripTrailingToggleText(content);
    if (!content || content.length < 8) continue;

    let author = '';
    const authorEl = Array.from(el.querySelectorAll('h2, h3, h4, strong'))
      .find(n => !isInComment(n, el) && (n.innerText || '').trim().length > 0);
    if (authorEl) {
      author = (authorEl.innerText || '').trim().split('\n')[0].trim();
    }

    let postUrl = (el.dataset && el.dataset.cmResolvedUrl) ? el.dataset.cmResolvedUrl : '';
    const postLinks = Array.from(el.querySelectorAll('a[href]')).filter(a => !isInComment(a, el));
    if (!postUrl) {
      for (const a of postLinks) {
        const norm = normalizePostUrl(a.href || a.getAttribute('href') || '');
        if (norm) {
          postUrl = norm;
          break;
        }
      }
    }
    if (!postUrl) {
      const allLinks = Array.from(el.querySelectorAll('a[href]'));
      for (const a of allLinks) {
        const norm = normalizePostUrl(a.href || a.getAttribute('href') || '');
        if (norm) {
          postUrl = norm;
          break;
        }
      }
    }

    let postTime = extractVisibleTime(el);

    if (!postUrl || !postTime) {
      const fiberInfo = extractFromReactFiber(el);
      if (!postUrl && fiberInfo.url) {
        postUrl = fiberInfo.url;
      }
      if (!postTime && fiberInfo.creationTime) {
        postTime = formatUnixTime(fiberInfo.creationTime);
      }
    }

    if (!postUrl) {
      for (const a of postLinks) {
        const fallback = normalizeFallbackMediaUrl(a.href || a.getAttribute('href') || '');
        if (fallback) {
          postUrl = fallback;
          break;
        }
      }
    }

    if (postUrl && el.dataset) {
      el.dataset.cmResolvedUrl = postUrl;
    }

    if (!postUrl && !postTime) continue;

    const elRect = el.getBoundingClientRect();
    const inOrAboveViewport = elRect.top < window.innerHeight - 20;

    results.push({
      author,
      content,
      post_url: postUrl,
      post_time: postTime,
      in_or_above_viewport: inOrAboveViewport
    });
  }

  return {
    url: window.location.href || '',
    title: document.title || '',
    article_count: containers.length,
    posts: results
  };
})()
"##
);

pub const CHECK_LOGIN_JS: &str = r#"
(() => {
  const url = window.location.href || '';
  const hasLoginForm = !!document.querySelector('input[name="email"][type="text"], input[name="pass"][type="password"]');
  const isCheckpoint =
    url.includes('/checkpoint') ||
    url.includes('/two_step_verification') ||
    url.includes('/auth_platform');
  return {
    url,
    title: document.title || '',
    needs_login: url.includes('/login') || hasLoginForm,
    checkpoint: isCheckpoint
  };
})()
"#;

pub const LIKE_POST_JS: &str = concat!(
    r##"
(() => {
"##,
    common_dom_helpers_js!(),
    r##"
  const norm = (s) => (s || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const root = document.querySelector('div[role="dialog"]') || document.querySelector('div[role="main"]') || document.body;

  const buttons = Array.from(root.querySelectorAll('div[role="button"], button'));
  for (const btn of buttons) {
    if (isInComment(btn, root)) continue;
    const aria = norm(btn.getAttribute('aria-label') || '');
    const txt = normalizeBtnText(btn);
    const pressed = (btn.getAttribute('aria-pressed') || '').toLowerCase();

    // Nếu đã like sẵn thì không bấm nữa (tránh bỏ like)
    if (
      pressed === 'true' ||
      aria.startsWith('bỏ thích') ||
      aria.startsWith('remove like') ||
      aria.startsWith('unlike')
    ) {
      if (
        aria.includes('thích') ||
        aria.includes('like') ||
        txt === 'thích' ||
        txt === 'like'
      ) {
        return { liked: false, already_liked: true };
      }
      continue;
    }

    const isLikeBtn =
      aria === 'thích' ||
      aria === 'like' ||
      txt === 'thích' ||
      txt === 'like';
    if (!isLikeBtn) continue;

    const r = btn.getBoundingClientRect();
    if (r.width === 0 && r.height === 0) continue;

    try {
      btn.scrollIntoView({ behavior: 'instant', block: 'center' });
      btn.click();
      return { liked: true, already_liked: false };
    } catch (_) {}
  }

  return { liked: false, already_liked: false };
})()
"##
);

pub const FOCUS_COMMENT_BOX_JS: &str = r#"
(() => {
  const commentBtns = Array.from(document.querySelectorAll('div[role="button"], span'))
    .filter(el => {
      const t = (el.innerText || '').trim().toLowerCase();
      return t === 'bình luận' || t === 'comment' || t === 'viết bình luận';
    });

  let box = document.querySelector('div[role="textbox"][contenteditable="true"][aria-label*="bình luận" i], div[role="textbox"][contenteditable="true"][aria-label*="comment" i], div[role="textbox"][contenteditable="true"]');
  if (!box && commentBtns.length > 0) {
    try { commentBtns[0].click(); } catch (_) {}
    box = document.querySelector('div[role="textbox"][contenteditable="true"]');
  }

  if (!box) return { ok: false, reason: 'Không tìm thấy ô nhập bình luận trên trang bài viết' };
  box.scrollIntoView({ behavior: 'smooth', block: 'center' });
  box.click();
  box.focus();
  return { ok: true };
})()
"#;

pub fn build_check_existing_comment_js(reply_snippet: &str) -> String {
    let snippet_json = serde_json::to_string(reply_snippet).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"
(() => {{
  const norm = (s) => (s || '')
    .replace(/[\u200b\u200c\u200d\ufeff\u00a0]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase();

  const targetSnippet = norm({snippet_json});
  if (targetSnippet.length < 4) return {{ exists: false }};

  const articles = Array.from(document.querySelectorAll('div[role="article"]'));
  for (const art of articles) {{
    const label = norm(art.getAttribute('aria-label') || '');
    const isCommentArt =
      label.includes('bình luận') ||
      label.includes('comment') ||
      label.includes('phản hồi') ||
      label.includes('reply') ||
      !!art.closest('ul');
    if (!isCommentArt) continue;
    const txt = norm(art.innerText || art.textContent);
    if (txt.includes(targetSnippet)) {{
      return {{ exists: true }};
    }}
  }}
  return {{ exists: false }};
}})()
"#,
        snippet_json = snippet_json
    )
}

pub fn build_check_comment_submit_js(reply_snippet: &str) -> String {
    let snippet_json = serde_json::to_string(reply_snippet).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"
(() => {{
  const norm = (s) => (s || '')
    .replace(/[\u200b\u200c\u200d\ufeff\u00a0]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase();

  const targetSnippet = norm({snippet_json});

  const boxes = Array.from(
    document.querySelectorAll(
      'div[role="textbox"][contenteditable="true"][aria-label*="bình luận" i], div[role="textbox"][contenteditable="true"][aria-label*="comment" i], div[role="textbox"][contenteditable="true"]'
    )
  );
  const activeBox =
    boxes.find(b => b === document.activeElement || b.contains(document.activeElement)) ||
    boxes[0] ||
    null;

  const boxText = activeBox ? norm(activeBox.innerText || activeBox.textContent) : '';
  const boxEmpty = boxText.length === 0;

  // Quét toàn bộ document.body vì Facebook render "Đang đăng..." / "Posting..." bên ngoài <form>
  const postingPatterns = [
    'đang đăng',
    'đang gửi',
    'đang xử lý',
    'posting',
    'sending'
  ];
  let isPosting = false;
  const statusNodes = Array.from(document.querySelectorAll('span, div[role="status"], div[aria-live]'));
  for (const el of statusNodes) {{
    if (el.children.length > 2) continue;
    const t = norm(el.innerText || el.textContent).replace(/[…\.]+$/g, '').trim();
    if (!t || t.length > 24) continue;
    if (postingPatterns.includes(t)) {{
      const r = el.getBoundingClientRect();
      if (r.width > 0 || r.height > 0) {{
        isPosting = true;
        break;
      }}
    }}
  }}

  // Kiểm tra bình luận optimistic đang gửi bị làm mờ (opacity < 0.9) hoặc đã hiển thị rõ nét
  let hasFadedComment = false;
  let commentVisible = false;
  if (targetSnippet.length >= 4) {{
    const articles = Array.from(document.querySelectorAll('div[role="article"]'));
    for (const art of articles) {{
      const label = norm(art.getAttribute('aria-label') || '');
      const isCommentArt =
        label.includes('bình luận') ||
        label.includes('comment') ||
        label.includes('phản hồi') ||
        label.includes('reply') ||
        !!art.closest('ul');
      if (!isCommentArt) continue;

      const txt = norm(art.innerText || art.textContent);
      if (!txt.includes(targetSnippet)) continue;

      let minOpacity = 1.0;
      let cur = art;
      for (let depth = 0; depth < 5 && cur && cur !== document.body; depth++) {{
        const op = parseFloat(window.getComputedStyle(cur).opacity || '1');
        if (!Number.isNaN(op) && op < minOpacity) minOpacity = op;
        cur = cur.parentElement;
      }}
      // Kiểm tra thêm các phần tử con trực tiếp chứa nội dung text (Facebook hay đặt opacity trên bubble)
      const innerNodes = Array.from(art.querySelectorAll('div, span')).slice(0, 30);
      for (const n of innerNodes) {{
        const op = parseFloat(window.getComputedStyle(n).opacity || '1');
        if (!Number.isNaN(op) && op > 0 && op < 0.85) {{
          const nt = norm(n.innerText || '');
          if (nt.includes(targetSnippet)) {{
            minOpacity = Math.min(minOpacity, op);
            break;
          }}
        }}
      }}

      if (minOpacity < 0.9) {{
        hasFadedComment = true;
      }} else {{
        commentVisible = true;
      }}
    }}
  }}

  const blockPatterns = [
    'bạn tạm thời bị chặn',
    'tính năng này tạm thời không khả dụng',
    'bình luận đã bị tắt',
    'không thể bình luận',
    'commenting has been turned off',
    'temporarily blocked',
    "you can't comment",
    "couldn't post comment",
    'không thể đăng bình luận',
    'người kiểm duyệt đã tắt bình luận'
  ];
  const pendingApprovalPatterns = [
    'đang chờ phê duyệt',
    'chờ quản trị viên',
    'pending approval',
    'awaiting admin approval'
  ];
  let commentBlocked = false;
  let blockReason = '';
  let pendingApproval = false;
  const noticeNodes = Array.from(
    document.querySelectorAll('div[role="dialog"], div[role="alert"], div[role="status"], span')
  );
  for (const el of noticeNodes) {{
    const rawText = (el.innerText || el.textContent || '').trim();
    const t = norm(rawText);
    if (!t || t.length > 220) continue;
    const r = el.getBoundingClientRect();
    if (r.width <= 0 && r.height <= 0) continue;

    if (!commentBlocked && blockPatterns.some(p => t.includes(p))) {{
      commentBlocked = true;
      blockReason = rawText.replace(/\s+/g, ' ').trim();
    }}
    if (!pendingApproval && pendingApprovalPatterns.some(p => t.includes(p))) {{
      pendingApproval = true;
    }}
    if (commentBlocked && pendingApproval) break;
  }}

  return {{
    box_empty: boxEmpty,
    is_posting: isPosting,
    has_faded_comment: hasFadedComment,
    comment_visible: commentVisible,
    comment_blocked: commentBlocked,
    block_reason: blockReason,
    pending_approval: pendingApproval
  }};
}})()
"#,
        snippet_json = snippet_json
    )
}

pub const CLICK_COMMENT_SUBMIT_BTN_JS: &str = r#"
(() => {
  const active = document.activeElement;
  const form = active && active.closest ? active.closest('form') : null;
  const root = form || document;
  const candidates = Array.from(
    root.querySelectorAll(
      '#focused-state-composer-submit [role="button"], div[role="button"][aria-label*="bình luận" i], div[role="button"][aria-label*="comment" i], button[type="submit"]'
    )
  );
  for (const btn of candidates) {
    if (btn.getAttribute('aria-disabled') === 'true' || btn.disabled) continue;
    const r = btn.getBoundingClientRect();
    if (r.width === 0 && r.height === 0) continue;
    try {
      btn.click();
      return { clicked: true };
    } catch (_) {}
  }
  return { clicked: false };
})()
"#;
