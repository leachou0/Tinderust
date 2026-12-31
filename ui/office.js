'use strict';
// Draws Word, PowerPoint, Excel, OpenDocument, EPUB, zip, font and table files without any program installed.
// Files are untrusted: text only ever goes in as text, and nothing inside a file can run.
const Office = (() => {
  const make = (tag, className = '', text) => { const n = document.createElement(tag); if (className) n.className = className; if (text !== undefined) n.textContent = text; return n; };
  const MB = 1 << 20;

  // ---- Zip ----
  /** Reads part of a file. The app hands out at most 2 MB at a time. */
  async function bytes(source, start, length) {
    const out = new Uint8Array(length);
    let got = 0;
    while (got < length) {
      const r = await fetch(source, { headers: { Range: `bytes=${start + got}-${start + length - 1}` } });
      if (r.status !== 206) break;
      const part = new Uint8Array(await r.arrayBuffer());
      if (!part.length) break;
      out.set(part.subarray(0, length - got), got);
      got += part.length;
    }
    return out.subarray(0, Math.min(got, length));
  }
  const view = (b) => new DataView(b.buffer, b.byteOffset, b.byteLength);
  function nameOf(raw) {
    try { return new TextDecoder('utf-8', { fatal: true }).decode(raw); } catch { return new TextDecoder('windows-1254').decode(raw); }
  }
  /** The list of files in a zip. Only the list is read, so a huge zip opens as fast as a small one. */
  async function openZip(source, size) {
    const tailAt = Math.max(0, size - 66000), tail = await bytes(source, tailAt, size - tailAt), t = view(tail);
    let end = tail.length - 22;
    while (end >= 0 && t.getUint32(end, true) !== 0x06054b50) end--;
    if (end < 0) throw new Error('not a zip');
    let count = t.getUint16(end + 10, true), length = t.getUint32(end + 12, true), at = t.getUint32(end + 16, true);
    if ((at === 0xffffffff || count === 0xffff || length === 0xffffffff) && end >= 20 && t.getUint32(end - 20, true) === 0x07064b50) {
      const big = view(await bytes(source, Number(t.getBigUint64(end - 12, true)), 56));
      count = Number(big.getBigUint64(32, true)); length = Number(big.getBigUint64(40, true)); at = Number(big.getBigUint64(48, true));
    }
    const list = await bytes(source, at, Math.min(length, 8 * MB)), d = view(list), files = new Map();
    for (let p = 0; p + 46 <= list.length && d.getUint32(p, true) === 0x02014b50;) {
      const n = d.getUint16(p + 28, true), x = d.getUint16(p + 30, true), c = d.getUint16(p + 32, true);
      const f = { locked: Boolean(d.getUint16(p + 8, true) & 1), method: d.getUint16(p + 10, true), packed: d.getUint32(p + 20, true), size: d.getUint32(p + 24, true), at: d.getUint32(p + 42, true) };
      for (let q = p + 46 + n, stop = q + x; q + 4 <= stop && stop <= list.length; q += 4 + d.getUint16(q + 2, true)) {
        if (d.getUint16(q, true) !== 1) continue;
        let r = q + 4; // sizes that did not fit in the short fields, in this fixed order
        for (const key of ['size', 'packed', 'at']) if (f[key] === 0xffffffff && r + 8 <= stop) { f[key] = Number(d.getBigUint64(r, true)); r += 8; }
      }
      files.set(nameOf(list.subarray(p + 46, p + 46 + n)).replaceAll('\\', '/'), f);
      p += 46 + n + x + c;
    }
    /** Unpacks one file, up to a limit. That also stops zip bombs. */
    async function read(name, limit = 16 * MB) {
      const f = files.get(name.replace(/^\//, ''));
      if (!f || f.locked || (f.method !== 0 && f.method !== 8)) return null;
      const head = view(await bytes(source, f.at, 30));
      const packed = await bytes(source, f.at + 30 + head.getUint16(26, true) + head.getUint16(28, true), Math.min(f.packed, limit));
      if (f.method === 0) return { data: packed, cut: packed.length < f.size };
      const reader = new Blob([packed]).stream().pipeThrough(new DecompressionStream('deflate-raw')).getReader();
      const parts = [];
      let total = 0;
      try {
        while (total < limit) { const { done, value } = await reader.read(); if (done) break; parts.push(value); total += value.length; }
        reader.cancel().catch(() => {});
      } catch {} // a part that was cut short still gives everything before the cut
      const data = new Uint8Array(await new Blob(parts).arrayBuffer());
      return { data, cut: data.length < f.size };
    }
    /** An XML part. `mend` is [last closing tag to keep, what to add after it] for parts that may be cut. */
    async function xml(name, limit, mend) {
      const part = await read(name, limit);
      if (!part) return null;
      let text = new TextDecoder().decode(part.data);
      if (part.cut) {
        const last = mend ? text.lastIndexOf(mend[0]) : -1;
        if (last < 0) return null;
        text = text.slice(0, last + mend[0].length) + mend[1];
      }
      const doc = new DOMParser().parseFromString(text, 'application/xml');
      return doc.getElementsByTagName('parsererror').length ? null : doc;
    }
    /** Links from one part to others: id -> { type, path }. */
    async function rels(name) {
      const cut = name.lastIndexOf('/') + 1, doc = await xml(`${name.slice(0, cut)}_rels/${name.slice(cut)}.rels`), out = new Map();
      for (const r of all(doc, 'Relationship')) {
        if (r.getAttribute('TargetMode') === 'External') continue;
        out.set(r.getAttribute('Id'), { type: r.getAttribute('Type').split('/').pop(), path: join(name.slice(0, cut), r.getAttribute('Target')) });
      }
      return out;
    }
    async function picture(name, img) {
      const type = { png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', bmp: 'image/bmp', webp: 'image/webp', svg: 'image/svg+xml' }[name?.split('.').pop().toLowerCase()];
      const part = type && (await read(name, 24 * MB));
      if (!part || part.cut) { img.remove(); return; }
      const src = URL.createObjectURL(new Blob([part.data], { type }));
      img.onload = () => URL.revokeObjectURL(src);
      img.onerror = () => { URL.revokeObjectURL(src); img.remove(); };
      img.src = src;
    }
    return { files, count, read, xml, rels, picture };
  }
  function join(folder, target) {
    const out = [];
    for (const step of (target.startsWith('/') ? target : folder + target).split('/')) { if (step === '..') out.pop(); else if (step && step !== '.') out.push(step); }
    return out.join('/');
  }

  // ---- XML helpers. They go by local name, because every program picks its own prefixes ----
  const all = (node, name) => (node ? [...node.getElementsByTagNameNS('*', name)] : []);
  const kids = (node, name) => (node ? [...node.children].filter((c) => !name || c.localName === name) : []);
  const kid = (node, ...path) => path.reduce((n, name) => (n ? [...n.children].find((c) => c.localName === name) : undefined), node);
  const attr = (node, name) => { if (node) for (const a of node.attributes) if (a.localName === name) return a.value; };
  const num = (node, name) => { const v = parseFloat(attr(node, name)); return Number.isFinite(v) ? v : undefined; };
  const isOn = (node) => Boolean(node) && !['0', 'false', 'off', 'none'].includes(attr(node, 'val'));
  const hex = (v) => (/^[0-9a-f]{6}$/i.test(v ?? '') ? `#${v}` : undefined);

  const note = (into, text) => into.append(make('p', 'doc-note', text));

  // ---- Word ----
  async function word(view, source, size) {
    const zip = await openZip(source, size);
    const main = [...(await zip.rels('')).values()].find((r) => r.type === 'officeDocument')?.path ?? 'word/document.xml';
    const [doc, links, styleDoc, listDoc] = await Promise.all([zip.xml(main), zip.rels(main), zip.xml(join(`${main}/`, '../styles.xml')), zip.xml(join(`${main}/`, '../numbering.xml'))]);
    const body = kid(doc?.documentElement, 'body');
    if (!body) throw new Error('no text');

    const styles = new Map(all(styleDoc, 'style').map((s) => [attr(s, 'styleId'), s]));
    const usual = [...styles.values()].find((s) => attr(s, 'type') === 'paragraph' && attr(s, 'default') === '1');
    const base = kid(styleDoc?.documentElement, 'docDefaults', 'rPrDefault', 'rPr');
    const chain = (id) => { const out = []; for (let s = styles.get(id); s && out.length < 12; s = styles.get(attr(kid(s, 'basedOn'), 'val'))) out.push(s); return out; };
    const first = (nodes, name) => { for (const n of nodes) { const found = kid(n, name); if (found) return found; } };

    const abstract = new Map(all(listDoc, 'abstractNum').map((a) => [attr(a, 'abstractNumId'), a]));
    const lists = new Map(kids(listDoc?.documentElement, 'num').map((n) => [attr(n, 'numId'), abstract.get(attr(kid(n, 'abstractNumId'), 'val'))]));
    const counts = new Map();
    function bullet(numPr) {
      const list = lists.get(attr(kid(numPr, 'numId'), 'val')), level = num(kid(numPr, 'ilvl'), 'val') ?? 0;
      const rule = kids(list, 'lvl').find((l) => num(l, 'ilvl') === level);
      if (!rule) return null;
      const now = counts.get(list) ?? counts.set(list, []).get(list);
      now.length = level + 1;
      now[level] = (now[level] ?? (num(kid(rule, 'start'), 'val') ?? 1) - 1) + 1;
      const kind = attr(kid(rule, 'numFmt'), 'val');
      const letter = (n) => String.fromCharCode(97 + ((n - 1) % 26));
      const roman = (n) => [[10, 'x'], [9, 'ix'], [5, 'v'], [4, 'iv'], [1, 'i']].reduce((s, [v, r]) => { while (n >= v) { s += r; n -= v; } return s; }, '');
      const show = (n) => ({ lowerLetter: letter(n), upperLetter: letter(n).toUpperCase(), lowerRoman: roman(n), upperRoman: roman(n).toUpperCase() }[kind] ?? String(n));
      const text = kind === 'bullet' ? '•' : kind === 'none' ? '' : (attr(kid(rule, 'lvlText'), 'val') ?? '').replace(/%(\d)/g, (_, d) => (Number(d) - 1 === level ? show(now[level]) : String(now[d - 1] ?? 1)));
      return { text, level };
    }
    function dress(node, props) {
      const get = (name) => first(props, name);
      if (isOn(get('b'))) node.style.fontWeight = '700';
      if (isOn(get('i'))) node.style.fontStyle = 'italic';
      const lines = [isOn(get('u')) && 'underline', isOn(get('strike')) && 'line-through'].filter(Boolean).join(' ');
      if (lines) node.style.textDecoration = lines;
      if (isOn(get('caps'))) node.style.textTransform = 'uppercase';
      const tall = num(get('sz'), 'val'), color = hex(attr(get('color'), 'val')), back = hex(attr(get('shd'), 'fill')) ?? { yellow: '#ff0', green: '#0f0', cyan: '#0ff', magenta: '#f0f', lightGray: '#d3d3d3' }[attr(get('highlight'), 'val')];
      if (tall) node.style.fontSize = `${Math.min(tall, 144) / 2}pt`;
      if (color) node.style.color = color;
      if (back) node.style.background = back;
      const lift = attr(get('vertAlign'), 'val');
      if (lift === 'superscript' || lift === 'subscript') { node.style.verticalAlign = lift === 'superscript' ? 'super' : 'sub'; node.style.fontSize = '.7em'; }
    }
    function drawing(node, into) {
      const id = attr(all(node, 'blip')[0], 'embed') ?? attr(all(node, 'imagedata')[0], 'id'), extent = all(node, 'extent')[0];
      if (id && links.get(id)) {
        const img = make('img');
        img.alt = '';
        const [w, h] = [num(extent, 'cx') / 9525, num(extent, 'cy') / 9525];
        if (w && h) { img.style.width = `${w}px`; img.style.aspectRatio = `${w} / ${h}`; }
        into.append(img);
        zip.picture(links.get(id).path, img);
      }
      for (const box of all(node, 'txbxContent').slice(0, 1)) { const area = make('span', 'doc-box'); into.append(area); blocks(box, area); }
    }
    function run(node, into, paragraph) {
      const own = kid(node, 'rPr'), look = [own, ...chain(attr(kid(own, 'rStyle'), 'val')).map((s) => kid(s, 'rPr'))];
      const span = make('span');
      dress(span, look);
      for (const c of node.children) {
        if (c.localName === 't') span.append(c.textContent);
        else if (c.localName === 'tab') span.append('\t');
        else if (c.localName === 'noBreakHyphen') span.append('\u2011');
        else if (c.localName === 'br' || c.localName === 'cr') { if (attr(c, 'type') === 'page') paragraph.classList.add('doc-break'); else span.append(make('br')); }
        else if (c.localName === 'drawing' || c.localName === 'pict') drawing(c, span);
        else if (c.localName === 'AlternateContent') for (const d of kids(kid(c, 'Choice') ?? kid(c, 'Fallback'))) drawing(d, span);
      }
      if (span.childNodes.length) into.append(span);
    }
    function inline(node, into, paragraph) {
      for (const c of node.children) {
        if (c.localName === 'r') run(c, into, paragraph);
        else if (['hyperlink', 'ins', 'smartTag', 'sdt', 'sdtContent', 'fldSimple'].includes(c.localName)) inline(c, into, paragraph); // deleted text is left out
      }
    }
    function paragraph(node) {
      const own = kid(node, 'pPr'), style = chain(attr(kid(own, 'pStyle'), 'val') ?? attr(usual, 'styleId'));
      const props = [own, ...style.map((s) => kid(s, 'pPr'))], p = make('p');
      dress(p, [...style.map((s) => kid(s, 'rPr')), base]);
      const side = { center: 'center', right: 'right', end: 'right', both: 'justify' }[attr(first(props, 'jc'), 'val')];
      if (side) p.style.textAlign = side;
      const gap = first(props, 'spacing');
      for (const [name, css] of [['before', 'marginTop'], ['after', 'marginBottom']]) if (num(gap, name) !== undefined) p.style[css] = `${Math.min(num(gap, name) / 20, 60)}pt`;
      const mark = first(props, 'numPr') && bullet(first(props, 'numPr'));
      if (mark) { p.classList.add('doc-item'); p.style.marginLeft = `${(mark.level + 1) * 24}px`; p.append(make('span', 'doc-mark', mark.text)); }
      else { const left = num(first(props, 'ind'), 'left') ?? num(first(props, 'ind'), 'start'); if (left > 0) p.style.marginLeft = `${Math.min(left / 20, 200)}pt`; }
      inline(node, p, p);
      if (!p.textContent && !p.querySelector('img')) p.append(make('br'));
      return p;
    }
    function table(node) {
      const t = make('table');
      for (const tr of kids(node, 'tr')) {
        const row = make('tr');
        for (const tc of kids(tr, 'tc')) {
          const cell = make('td'), props = kid(tc, 'tcPr'), back = hex(attr(kid(props, 'shd'), 'fill')), merge = kid(props, 'vMerge');
          cell.colSpan = Math.min(num(kid(props, 'gridSpan'), 'val') ?? 1, 60);
          if (back) cell.style.background = back;
          if (merge && attr(merge, 'val') !== 'restart') cell.style.borderTopColor = 'transparent';
          blocks(tc, cell);
          row.append(cell);
        }
        t.append(row);
      }
      return t;
    }
    let left = 800; // blocks, enough for about 40 pages
    function blocks(node, into) {
      for (const c of node.children) {
        if (left <= 0) return;
        if (c.localName === 'p') { left--; into.append(paragraph(c)); }
        else if (c.localName === 'tbl') { left--; into.append(table(c)); }
        else if (c.localName === 'sdt') blocks(kid(c, 'sdtContent') ?? c, into);
      }
    }
    const paper = make('article', 'doc-paper');
    blocks(body, paper);
    view.append(paper);
    if (left <= 0) note(view, t('This is the start of a longer document.'));
  }

  // ---- PowerPoint ----
  async function slides(view, source, size) {
    const zip = await openZip(source, size), cache = new Map();
    const part = (path) => { // each layout and theme is read once
      if (!cache.has(path)) cache.set(path, Promise.all([zip.xml(path), zip.rels(path)]).then(([doc, links]) => ({ path, doc, links, find: (type) => [...links.values()].find((r) => r.type === type)?.path })));
      return cache.get(path);
    };
    const main = await part([...(await zip.rels('')).values()].find((r) => r.type === 'officeDocument')?.path ?? 'ppt/presentation.xml');
    const frame = all(main.doc, 'sldSz')[0], W = num(frame, 'cx') || 12192000, H = num(frame, 'cy') || 6858000;
    const order = all(main.doc, 'sldId').map((s) => main.links.get([...s.attributes].find((a) => a.localName === 'id' && a.prefix)?.value)?.path).filter(Boolean);
    if (!order.length) throw new Error('no slides');
    const point = (hundredths) => `${((hundredths / 100) * 12700 * 100) / W}cqw`; // text scales with the slide

    async function slide(path) {
      const own = await part(path), layout = own.find('slideLayout') && (await part(own.find('slideLayout')));
      const master = layout?.find('slideMaster') && (await part(layout.find('slideMaster'))), theme = master?.find('theme') && (await part(master.find('theme')));
      const tones = kid(theme?.doc?.documentElement, 'themeElements', 'clrScheme'), map = all(master?.doc, 'clrMap')[0];
      const fonts = kid(theme?.doc?.documentElement, 'themeElements', 'fontScheme');
      /** A color such as "accent1, 40% lighter" as CSS. */
      function tone(node, stand) {
        const c = node?.children[0];
        if (!c) return undefined;
        let color = hex(attr(c, 'val')) ?? hex(attr(c, 'lastClr'));
        if (c.localName === 'schemeClr') {
          const name = attr(c, 'val');
          if (name === 'phClr') color = stand;
          else { const base = kid(tones, attr(map, name) ?? name)?.children[0]; color = hex(attr(base, 'lastClr')) ?? hex(attr(base, 'val')); }
        }
        if (c.localName === 'prstClr') color = CSS.supports('color', attr(c, 'val')) ? attr(c, 'val') : undefined;
        if (!color) return undefined;
        const get = (name) => (num(kid(c, name), 'val') ?? NaN) / 100000;
        const mod = get('lumMod'), off = get('lumOff'), tint = get('tint'), shade = get('shade'), alpha = get('alpha');
        if (mod >= 0 || off >= 0) color = `hsl(from ${color} h s calc(l * ${mod >= 0 ? mod : 1} + ${(off >= 0 ? off : 0) * 100}))`;
        if (tint >= 0) color = `color-mix(in srgb, ${color} ${tint * 100}%, #fff)`;
        if (shade >= 0) color = `color-mix(in srgb, ${color} ${shade * 100}%, #000)`;
        if (alpha >= 0) color = `rgb(from ${color} r g b / ${alpha})`;
        return color;
      }
      function fill(node, stand) {
        const solid = kid(node, 'solidFill'), blend = kid(node, 'gradFill');
        if (solid) return tone(solid, stand);
        if (!blend) return undefined;
        const stops = kids(kid(blend, 'gsLst'), 'gs').map((g) => [num(g, 'pos') / 1000, tone(g, stand)]).filter((s) => s[1]).sort((a, b) => a[0] - b[0]);
        return stops.length > 1 ? `linear-gradient(${(num(kid(blend, 'lin'), 'ang') ?? 5400000) / 60000 + 90}deg, ${stops.map(([at, c]) => `${c} ${at}%`).join(', ')})` : stops[0]?.[1];
      }
      const page = make('section', 'doc-slide');
      page.style.aspectRatio = `${W} / ${H}`;
      page.style.setProperty('--shape', W / H);
      const sheet = make('div');
      page.append(sheet);
      const font = attr(kid(fonts, 'minorFont', 'latin'), 'typeface'), headFont = attr(kid(fonts, 'majorFont', 'latin'), 'typeface');
      const family = (name) => { const real = name === '+mj-lt' ? headFont : name === '+mn-lt' ? font : name; return real ? `"${real.replace(/["\\]/g, '')}", "Segoe UI", sans-serif` : '"Segoe UI", sans-serif'; };
      sheet.style.fontFamily = family(font);

      function picture(from, id, crop, into) {
        const link = from.links.get(id);
        if (!link) return;
        const img = make('img'), side = (name) => (num(crop, name) ?? 0) / 100000, [l, t, r, b] = ['l', 't', 'r', 'b'].map(side);
        img.alt = '';
        Object.assign(img.style, { width: `${100 / (1 - l - r)}%`, height: `${100 / (1 - t - b)}%`, left: `${(-l * 100) / (1 - l - r)}%`, top: `${(-t * 100) / (1 - t - b)}%` });
        into.append(img);
        zip.picture(link.path, img);
      }
      for (const from of [own, layout, master]) { // the nearest background wins
        const bg = kid(from?.doc?.documentElement, 'cSld', 'bg');
        if (!bg) continue;
        const props = kid(bg, 'bgPr'), image = kid(props, 'blipFill', 'blip');
        sheet.style.background = fill(props) ?? tone(kid(bg, 'bgRef')) ?? '#fff';
        if (image) { const back = make('div', 'doc-shape'); back.style.inset = '0'; sheet.append(back); picture(from, attr(image, 'embed'), null, back); }
        break;
      }
      const textColor = tone({ children: [{ localName: 'schemeClr', attributes: [{ localName: 'val', value: 'tx1' }], children: [] }] }) ?? '#000';

      const holder = (sp) => all(kids(sp)[0], 'ph')[0];
      const twin = (from, ph) => {
        if (!ph || !from) return undefined;
        const type = attr(ph, 'type') ?? 'body', index = attr(ph, 'idx'), alike = { ctrTitle: 'title', subTitle: 'body', obj: 'body' };
        const list = all(from.doc, 'sp').filter(holder), kind = (s) => attr(holder(s), 'type') ?? 'body';
        return list.find((s) => index !== undefined && attr(holder(s), 'idx') === index) ?? list.find((s) => kind(s) === type) ?? list.find((s) => (alike[kind(s)] ?? kind(s)) === (alike[type] ?? type));
      };
      function text(sp, body, box, ph, twins, from) {
        const kind = attr(ph, 'type'), group = kind === 'title' || kind === 'ctrTitle' ? 'titleStyle' : ph ? 'bodyStyle' : 'otherStyle';
        const sources = [kid(body, 'lstStyle'), ...twins.map((t) => kid(t, 'txBody', 'lstStyle')), kid(master?.doc?.documentElement, 'txStyles', group), ph ? null : all(main.doc, 'defaultTextStyle')[0]].filter(Boolean);
        const settings = [body, ...twins.map((t) => kid(t, 'txBody'))].map((b) => kid(b, 'bodyPr'));
        const setting = (name) => { for (const s of settings) if (attr(s, name) !== undefined) return attr(s, name); };
        const shrink = (num(kid(settings[0], 'normAutofit'), 'fontScale') ?? 100000) / 100000;
        const area = make('div', 'doc-text');
        area.style.justifyContent = { ctr: 'center', b: 'flex-end' }[setting('anchor')] ?? 'flex-start';
        area.style.padding = [['tIns', 45720], ['rIns', 91440], ['bIns', 45720], ['lIns', 91440]].map(([n, d]) => `${((Number(setting(n) ?? d) || 0) * 100) / W}cqw`).join(' ');
        if (setting('wrap') === 'none') area.style.whiteSpace = 'pre';
        const styleColor = tone(kid(sp, 'style', 'fontRef'));
        const numbers = [];
        for (const p of kids(body, 'p')) {
          const pPr = kid(p, 'pPr'), level = num(pPr, 'lvl') ?? 0, line = make('p');
          const ranks = [pPr, ...sources.map((s) => kid(s, `lvl${level + 1}pPr`))].filter(Boolean);
          const look = (name) => { for (const r of ranks) if (attr(r, name) !== undefined) return attr(r, name); };
          const letters = ranks.map((r) => kid(r, 'defRPr')).filter(Boolean);
          line.style.textAlign = { ctr: 'center', r: 'right', just: 'justify' }[look('algn')] ?? 'left';
          const indent = Number(look('marL') ?? 0);
          if (indent) line.style.paddingLeft = `${(indent * 100) / W}cqw`;
          const before = ranks.map((r) => num(kid(r, 'spcBef', 'spcPts'), 'val')).find((v) => v !== undefined);
          if (before) line.style.marginTop = point(before * shrink);
          let biggest = 0;
          for (const r of p.children) {
            if (r.localName === 'br') { line.append(make('br')); continue; }
            if (r.localName !== 'r' && r.localName !== 'fld') continue;
            const props = [kid(r, 'rPr'), ...letters].filter(Boolean), of = (name) => { for (const x of props) if (attr(x, name) !== undefined) return attr(x, name); };
            const span = make('span', '', kid(r, 't')?.textContent ?? ''), tall = Number(of('sz') ?? 1800) * shrink;
            biggest = Math.max(biggest, tall);
            span.style.fontSize = point(tall);
            if (of('b') === '1' || of('b') === 'true') span.style.fontWeight = '700';
            if (of('i') === '1' || of('i') === 'true') span.style.fontStyle = 'italic';
            if ((of('u') ?? 'none') !== 'none') span.style.textDecoration = 'underline';
            const face = props.map((x) => attr(kid(x, 'latin'), 'typeface')).find(Boolean);
            if (face) span.style.fontFamily = family(face);
            span.style.color = (kid(kid(r, 'rPr'), 'solidFill') && fill(kid(r, 'rPr'))) ?? styleColor ?? props.map((x) => fill(x)).find(Boolean) ?? textColor;
            line.append(span);
          }
          const marked = ranks.find((r) => kid(r, 'buChar') || kid(r, 'buAutoNum') || kid(r, 'buNone'));
          if (biggest && marked && !kid(marked, 'buNone')) {
            numbers.length = level + 1;
            numbers[level] = (numbers[level] ?? 0) + 1;
            const char = attr(kid(marked, 'buChar'), 'char') ?? `${numbers[level]}.`;
            const dot = make('span', 'doc-dot', /[\uf000-\uf0ff]/.test(char) || char === 'Ø' || char === '§' ? '•' : char);
            dot.style.fontSize = point(biggest);
            dot.style.color = line.querySelector('span').style.color;
            line.prepend(dot);
          }
          if (!line.childNodes.length) { line.append(make('br')); line.style.fontSize = point(Number(attr(kid(p, 'endParaRPr'), 'sz') ?? attr(letters[0], 'sz') ?? 1800) * shrink); }
          area.append(line);
        }
        box.append(area);
      }
      /** Draws the shapes of a tree. `fit` turns a group's own units into slide units. */
      function shapes(tree, from, fit, ownOnly) {
        for (const node of tree?.children ?? []) {
          const kind = node.localName;
          if (kind === 'AlternateContent') { shapes(kid(node, 'Fallback') ?? kid(node, 'Choice'), from, fit, ownOnly); continue; }
          if (!['sp', 'pic', 'grpSp', 'graphicFrame', 'cxnSp'].includes(kind)) continue;
          const ph = holder(node);
          if ((ph && ownOnly) || attr(kid(kids(node)[0], 'cNvPr'), 'hidden') === '1') continue; // empty placeholders of the layout
          const twins = ph ? [from === own ? twin(layout, ph) : null, twin(master, ph)].filter(Boolean) : [];
          const props = kid(node, 'spPr') ?? kid(node, 'grpSpPr');
          const place = [node, ...twins].map((n) => kid(n, 'spPr', 'xfrm') ?? kid(n, 'grpSpPr', 'xfrm') ?? kid(n, 'xfrm')).find((x) => kid(x, 'off'));
          if (!place) continue;
          const off = kid(place, 'off'), ext = kid(place, 'ext'), x = fit.x + num(off, 'x') * fit.w, y = fit.y + num(off, 'y') * fit.h, w = num(ext, 'cx') * fit.w, h = num(ext, 'cy') * fit.h;
          if (kind === 'grpSp') {
            const o = kid(place, 'chOff'), e = kid(place, 'chExt'), sw = w / (num(e, 'cx') || num(ext, 'cx') || 1), sh = h / (num(e, 'cy') || num(ext, 'cy') || 1);
            shapes(node, from, { x: x - (num(o, 'x') ?? 0) * sw, y: y - (num(o, 'y') ?? 0) * sh, w: sw, h: sh }, ownOnly);
            continue;
          }
          const box = make('div', 'doc-shape'), turn = num(place, 'rot');
          Object.assign(box.style, { left: `${(x * 100) / W}%`, top: `${(y * 100) / H}%`, width: `${(w * 100) / W}%`, height: `${(h * 100) / H}%` });
          if (turn) box.style.rotate = `${turn / 60000}deg`;
          sheet.append(box);
          const shape = attr(kid(props, 'prstGeom'), 'prst');
          if (kind === 'pic') { box.classList.add('doc-pic'); picture(from, attr(kid(node, 'blipFill', 'blip'), 'embed'), kid(node, 'blipFill', 'srcRect'), box); }
          if (kind === 'graphicFrame') { grid(all(node, 'tbl')[0], box, from); continue; }
          if (shape === 'ellipse') box.style.borderRadius = '50%';
          if (shape?.startsWith('round')) box.style.borderRadius = `${(Math.min(w, h) * 16.7) / W}cqw`;
          const look = kid(node, 'style'), styled = num(kid(look, 'fillRef'), 'idx') > 0 ? tone(kid(look, 'fillRef')) : undefined;
          // A free form would turn into a plain block that could cover text, so it stays empty.
          const back = kid(props, 'noFill') || kid(props, 'custGeom') || kind === 'cxnSp' ? undefined : fill(props) ?? styled ?? twins.map((t) => fill(kid(t, 'spPr'))).find(Boolean);
          if (back) box.style.background = back;
          const ln = kid(props, 'ln'), edge = kid(ln, 'noFill') || kid(props, 'custGeom') ? undefined : fill(ln) ?? (num(kid(look, 'lnRef'), 'idx') > 0 ? tone(kid(look, 'lnRef')) : undefined);
          if (edge && !edge.startsWith('linear')) {
            const thick = `max(1px, ${((num(ln, 'w') ?? 9525) * 100) / W}cqw)`;
            if (kind !== 'cxnSp') box.style.border = `${thick} solid ${edge}`;
            else if (w < 20000 || h < 20000) box.style[w > h ? 'borderTop' : 'borderLeft'] = `${thick} solid ${edge}`;
          }
          const words = kid(node, 'txBody');
          if (words) text(node, words, box, ph, twins, from);
        }
      }
      function grid(tbl, box, from) {
        if (!tbl) { box.classList.add('doc-chart'); box.append(make('span', '', t('Chart or diagram'))); return; }
        const t = make('table'), widths = kids(kid(tbl, 'tblGrid'), 'gridCol').map((c) => num(c, 'w') || 1), total = widths.reduce((a, b) => a + b, 0);
        for (const [i, tr] of kids(tbl, 'tr').entries()) {
          const row = make('tr');
          let column = 0;
          for (const tc of kids(tr, 'tc')) {
            const at = column++;
            if (attr(tc, 'hMerge') === '1' || attr(tc, 'vMerge') === '1') continue;
            const cell = make('td'), back = fill(kid(tc, 'tcPr'));
            cell.colSpan = num(tc, 'gridSpan') ?? 1;
            cell.rowSpan = num(tc, 'rowSpan') ?? 1;
            if (!i) cell.style.width = `${(widths[at] / total) * 100}%`;
            if (back) cell.style.background = back;
            text(tc, kid(tc, 'txBody'), cell, null, [], from);
            row.append(cell);
          }
          t.append(row);
        }
        box.style.height = 'auto';
        box.append(t);
      }
      const whole = { x: 0, y: 0, w: 1, h: 1 }, tree = (from) => kid(from?.doc?.documentElement, 'cSld', 'spTree');
      const hides = (from) => attr(from?.doc?.documentElement, 'showMasterSp') === '0';
      if (!hides(own)) { if (!hides(layout)) shapes(tree(master), master, whole, true); shapes(tree(layout), layout, whole, true); }
      shapes(tree(own), own, whole, false);
      return page;
    }
    const most = 80;
    for (const [i, path] of order.slice(0, most).entries()) {
      if (i && !view.isConnected) return; // the user has moved on
      const page = await slide(path).catch(() => null);
      if (page) view.append(page);
    }
    if (order.length > most) note(view, t('Showing the first {n} of {all} slides.', { n: most, all: order.length }));
  }

  // ---- Tables ----
  const letters = (n) => { let s = ''; for (n++; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s; return s; };
  const ROWS = 300, COLUMNS = 40;
  /** rows: [row number, [text, isNumber][]]. */
  function table(rows, into) {
    const wide = Math.min(COLUMNS, Math.max(1, ...rows.map((r) => r[1].length))), t = make('table', 'doc-grid'), head = make('tr');
    head.append(make('th'));
    for (let c = 0; c < wide; c++) head.append(make('th', '', letters(c)));
    t.append(head);
    for (const [number, cells] of rows) {
      const row = make('tr');
      row.append(make('th', '', String(number)));
      for (let c = 0; c < wide; c++) row.append(make('td', cells[c]?.[1] ? 'doc-number' : '', cells[c]?.[0] ?? ''));
      t.append(row);
    }
    into.append(t);
  }
  async function sheet(view, source, size) {
    const zip = await openZip(source, size);
    const main = [...(await zip.rels('')).values()].find((r) => r.type === 'officeDocument')?.path ?? 'xl/workbook.xml';
    const [book, links, words, look] = await Promise.all([zip.xml(main), zip.rels(main), zip.xml(join(`${main}/`, '../sharedStrings.xml'), 12 * MB, ['</si>', '</sst>']), zip.xml(join(`${main}/`, '../styles.xml'))]);
    const shared = kids(words?.documentElement, 'si').map((s) => all(s, 't').filter((t) => t.parentNode.localName !== 'rPh').map((t) => t.textContent).join(''));
    const custom = new Map(all(look, 'numFmt').map((n) => [num(n, 'numFmtId'), attr(n, 'formatCode')]));
    const BUILT = { 1: '0', 2: '0.00', 3: '#,##0', 4: '#,##0.00', 9: '0%', 10: '0.00%', 14: 'd/m/yyyy', 15: 'd-mmm-yy', 16: 'd-mmm', 17: 'mmm-yy', 18: 'h:mm', 19: 'h:mm:ss', 20: 'h:mm', 21: 'h:mm:ss', 22: 'd/m/yyyy h:mm' };
    const formats = kids(kid(look?.documentElement, 'cellXfs'), 'xf').map((x) => { const id = num(x, 'numFmtId'); return custom.get(id) ?? BUILT[id] ?? ''; });
    const shift = attr(all(book, 'workbookPr')[0], 'date1904') === '1' ? 1462 : 0;
    function number(text, style) {
      const v = Number(text), code = (formats[style] ?? '').split(';')[0], bare = code.replace(/"[^"]*"|\[[^\]]*\]|\\./g, '');
      if (!Number.isFinite(v)) return text;
      if (/[dmyhs]/i.test(bare) && !/general/i.test(bare)) {
        const when = new Date(Math.round((v + shift - 25569) * 86400) * 1000), day = /[dy]/i.test(bare), time = /[hs]/i.test(bare);
        if (Number.isNaN(when.getTime())) return text;
        return when.toLocaleString(undefined, { timeZone: 'UTC', ...(day && { dateStyle: 'medium' }), ...((time || !day) && { timeStyle: 'short' }) });
      }
      const digits = /\.(0+)/.exec(bare)?.[1].length ?? 0;
      if (bare.includes('%')) return `${(v * 100).toFixed(digits)}%`;
      const sign = /"([^"]{1,4})"|\[\$([^\]-]+)|([$€£₺])/.exec(code), mark = sign?.[1] ?? sign?.[2] ?? sign?.[3] ?? '';
      if (/[0#]/.test(bare)) { const shown = v.toLocaleString(undefined, { minimumFractionDigits: digits, maximumFractionDigits: digits, useGrouping: bare.includes(',') }); return sign && sign.index > code.search(/[0#]/) ? `${shown} ${mark.trim()}` : `${mark}${shown}`; }
      return String(Number(v.toPrecision(12)));
    }
    const sheets = all(book, 'sheet').filter((s) => !attr(s, 'state')?.toLowerCase().includes('hidden')).map((s) => [attr(s, 'name'), links.get([...s.attributes].find((a) => a.localName === 'id' && a.prefix)?.value)?.path]).filter((s) => s[1]);
    if (!sheets.length) throw new Error('no sheets');
    for (const [i, [name, path]] of sheets.slice(0, 8).entries()) {
      if (i && !view.isConnected) return;
      const doc = await zip.xml(path, 6 * MB, ['</row>', '</sheetData></worksheet>']), rows = [], found = kids(kid(doc?.documentElement, 'sheetData'), 'row');
      for (const [r, row] of found.slice(0, ROWS).entries()) {
        const cells = [];
        for (const [n, c] of kids(row, 'c').entries()) {
          const ref = /^[A-Z]+/.exec(attr(c, 'r') ?? '')?.[0], at = ref ? [...ref].reduce((a, l) => a * 26 + l.charCodeAt(0) - 64, 0) - 1 : n;
          if (at >= COLUMNS) break;
          const type = attr(c, 't'), v = kid(c, 'v')?.textContent ?? '';
          cells[at] = type === 's' ? [shared[v] ?? '', false] : type === 'inlineStr' ? [all(c, 't').map((t) => t.textContent).join(''), false] : type === 'b' ? [v === '1' ? 'TRUE' : 'FALSE', false] : type === 'str' || type === 'e' ? [v, false] : v === '' ? ['', false] : [number(v, num(c, 's') ?? 0), true];
        }
        rows.push([num(row, 'r') ?? r + 1, cells]);
      }
      view.append(make('h4', 'doc-name', name));
      if (rows.length) table(rows, view); else note(view, t('This sheet is empty.'));
      if (found.length > ROWS) note(view, t('Showing the first {n} rows.', { n: ROWS }));
    }
    if (sheets.length > 8) note(view, t('Showing the first {n} of {all} sheets.', { n: 8, all: sheets.length }));
  }
  function csv(view, text) {
    const top = text.slice(0, text.indexOf('\n') < 0 ? undefined : text.indexOf('\n')), mark = [',', ';', '\t'].reduce((a, b) => (top.split(b).length > top.split(a).length ? b : a));
    const rows = [];
    let row = [], cell = '', quoted = false;
    for (let i = 0; i < text.length && rows.length < ROWS; i++) {
      const c = text[i];
      if (quoted) { if (c !== '"') cell += c; else if (text[i + 1] === '"') { cell += c; i++; } else quoted = false; }
      else if (c === '"' && !cell) quoted = true;
      else if (c === mark) { row.push(cell); cell = ''; }
      else if (c === '\n') { row.push(cell.replace(/\r$/, '')); rows.push(row); row = []; cell = ''; }
      else cell += c;
    }
    if (rows.length < ROWS && (cell || row.length)) rows.push([...row, cell]);
    table(rows.map((r, i) => [i + 1, r.map((v) => [v, /^\s*-?[\d.,]+\s*%?\s*$/.test(v)])]), view);
    if (rows.length >= ROWS) note(view, t('Showing the first {n} rows.', { n: ROWS }));
  }

  // ---- OpenDocument ----
  async function odf(view, source, size) {
    const zip = await openZip(source, size), doc = await zip.xml('content.xml'), body = kid(doc?.documentElement, 'body')?.children[0];
    if (!body) throw new Error('no content');
    let left = 800;
    const inline = (node, into) => {
      for (const c of node.childNodes) {
        if (c.nodeType === 3) into.append(c.data);
        else if (c.localName === 'tab') into.append('\t');
        else if (c.localName === 's') into.append(' '.repeat(Math.min(num(c, 'c') ?? 1, 100)));
        else if (c.localName === 'line-break') into.append(make('br'));
        else if (c.localName === 'image') { const img = make('img'); img.alt = ''; into.append(img); zip.picture(attr(c, 'href'), img); }
        else if (c.nodeType === 1 && !['annotation', 'note', 'tracked-changes'].includes(c.localName)) inline(c, into);
      }
    };
    const blocks = (node, into) => {
      for (const c of node.children) {
        if (left-- <= 0) return;
        if (c.localName === 'h') { const h = make('p', 'doc-head'); h.style.fontSize = `${Math.max(12, 22 - 2 * (num(c, 'outline-level') ?? 1))}pt`; inline(c, h); into.append(h); }
        else if (c.localName === 'p') { const p = make('p'); inline(c, p); if (!p.childNodes.length) p.append(make('br')); into.append(p); }
        else if (c.localName === 'list') for (const item of kids(c, 'list-item')) { const li = make('div', 'doc-item'); li.style.marginLeft = '24px'; li.append(make('span', 'doc-mark', '•')); blocks(item, li); into.append(li); }
        else if (c.localName === 'table') { const t = make('table'); for (const r of all(c, 'table-row').slice(0, ROWS)) { const tr = make('tr'); for (const d of kids(r, 'table-cell')) { const td = make('td'); blocks(d, td); tr.append(td); } t.append(tr); } into.append(t); }
        else if (['section', 'frame', 'text-box', 'g', 'custom-shape', 'image'].includes(c.localName)) { if (c.localName === 'image') { const img = make('img'); img.alt = ''; into.append(img); zip.picture(attr(c, 'href'), img); } else blocks(c, into); }
      }
    };
    if (body.localName === 'spreadsheet') {
      for (const t of kids(body, 'table').slice(0, 8)) {
        const rows = [];
        let number = 1;
        for (const r of all(t, 'table-row')) {
          const cells = [];
          for (const c of kids(r).filter((x) => x.localName.endsWith('table-cell'))) {
            const text = kids(c, 'p').map((p) => p.textContent).join('\n'), times = num(c, 'number-columns-repeated') ?? 1;
            for (let i = 0; i < times && cells.length < COLUMNS; i++) cells.push([text, attr(c, 'value-type') === 'float']);
          }
          while (cells.length && !cells.at(-1)[0]) cells.pop();
          const times = num(r, 'number-rows-repeated') ?? 1;
          if (cells.length) for (let i = 0; i < times && rows.length < ROWS; i++) rows.push([number + i, cells]);
          number += times;
        }
        view.append(make('h4', 'doc-name', attr(t, 'name') ?? 'Sheet'));
        if (rows.length) table(rows, view); else note(view, t('This sheet is empty.'));
      }
    } else for (const part of body.localName === 'presentation' ? kids(body, 'page').slice(0, 80) : [body]) { const paper = make('article', 'doc-paper'); blocks(part, paper); view.append(paper); }
  }

  // ---- Books, zips and fonts ----
  async function book(view, source, size) {
    const zip = await openZip(source, size), opf = attr(all(await zip.xml('META-INF/container.xml'), 'rootfile')[0], 'full-path'), doc = await zip.xml(opf);
    const items = new Map(all(doc, 'item').map((i) => [attr(i, 'id'), i])), path = (item) => join(opf.slice(0, opf.lastIndexOf('/') + 1), decodeURIComponent(attr(item, 'href')));
    const paper = make('article', 'doc-paper'), cover = [...items.values()].find((i) => attr(i, 'properties')?.includes('cover-image')) ?? items.get(attr(all(doc, 'meta').find((m) => attr(m, 'name') === 'cover'), 'content'));
    if (cover) { const img = make('img', 'doc-cover'); img.alt = ''; paper.append(img); zip.picture(path(cover), img); }
    for (const name of ['title', 'creator']) { const found = all(doc, name)[0]; if (found) paper.append(make('p', name === 'title' ? 'doc-title' : 'doc-by', found.textContent)); }
    let left = 200;
    for (const ref of all(doc, 'itemref').slice(0, 12)) {
      const item = items.get(attr(ref, 'idref')), part = item && left > 0 && (await zip.read(path(item), 2 * MB));
      if (!part) continue;
      const page = new DOMParser().parseFromString(new TextDecoder().decode(part.data), 'text/html'); // never shown, only read for its text
      for (const n of page.querySelectorAll('h1, h2, h3, h4, p, li')) { const text = n.textContent.trim(); if (text && left-- > 0) paper.append(make('p', /^H/.test(n.tagName) ? 'doc-head' : '', text)); }
    }
    view.append(paper);
    if (left <= 0) note(view, t('This is the start of the book.'));
  }
  function listing(view, files, count, say) {
    const box = make('div', 'doc-list'), most = 1000, total = files.reduce((n, f) => n + f[1], 0);
    box.append(make('p', '', t(count === 1 ? '{n} file inside, {size} when unpacked' : '{n} files inside, {size} when unpacked', { n: count.toLocaleString(language), size: say(total) })));
    const list = make('ul');
    for (const [name, size] of files.slice(0, most)) { const li = make('li'), cut = name.lastIndexOf('/') + 1, b = make('b'); b.append(make('i', '', name.slice(0, cut)), name.slice(cut)); b.title = name; li.append(b, make('span', '', say(size))); list.append(li); }
    box.append(list);
    if (files.length > most) note(box, t('Showing the first {n} files.', { n: most.toLocaleString(language) }));
    view.append(box);
  }
  async function zip(view, source, size, say) {
    const z = await openZip(source, size), files = [...z.files].filter(([name]) => !name.endsWith('/'));
    listing(view, files.map(([name, f]) => [name, f.size]), files.length, say);
    if (files.some(([, f]) => f.locked)) note(view, t('A password is needed to unpack this.'));
  }
  /** Lines from Windows' tar: rights, links, owner, group, size, month, day, time, name. */
  function archive(view, text, say) {
    const files = [];
    for (const line of text.split(/\r?\n/)) { const m = /^(\S)\S*\s+\d+\s+\S+\s+\S+\s+(\d+)\s+\S+\s+\S+\s+\S+\s(.+)$/.exec(line); if (m && m[1] !== 'd') files.push([m[3], Number(m[2])]); }
    if (!files.length) throw new Error('empty');
    listing(view, files, files.length, say);
  }
  let fonts = 0;
  async function font(view, source, size) {
    if (size > 40 * MB) throw new Error('too large');
    const name = `Preview ${++fonts}`, face = new FontFace(name, (await bytes(source, 0, size)).slice().buffer);
    await face.load();
    document.fonts.add(face);
    const box = make('div', 'doc-font');
    box.style.fontFamily = `"${name}", "Segoe UI"`;
    for (const [text, tall] of [['Aa Bb Cc', 64], ['The quick brown fox jumps over the lazy dog', 30], ['Pijamalı hasta yağız şoföre çabucak güvendi', 24], ['ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz', 18], ['0123456789 !?&@#%()€$', 24]]) { const p = make('p', '', text); p.style.fontSize = `${tall}px`; box.append(p); }
    view.append(box);
    return () => document.fonts.delete(face);
  }
  return { word, slides, sheet, odf, book, zip, font, csv, archive };
})();
