'use strict';
const $ = (id) => document.getElementById(id);
const el = (tag, props = {}, ...children) => {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
};
const ICONS = {
  cards: '<rect x="8" y="3" width="12" height="15" rx="2"/><path d="m5 7-1.3.4a2 2 0 0 0-1.3 2.5l3 9.3a2 2 0 0 0 2.5 1.3L14 18.6"/>',
  downloads: '<path d="M12 4v11m-5-5 5 5 5-5M4 20h16"/>',
  pictures: '<rect x="3" y="4" width="18" height="16" rx="2.5"/><circle cx="8.5" cy="9.5" r="1.5"/><path d="m21 16-5-5L5 20"/>',
  videos: '<rect x="3" y="5" width="18" height="14" rx="2.5"/><path d="m10 9 5 3-5 3z"/>',
  music: '<path d="M9 18V6l11-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="17.5" cy="16" r="2.5"/>',
  desktop: '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8m-4-4v4"/>',
  documents: '<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8zM14 3v5h5M9 13h6m-6 4h6"/>',
  folder: '<path d="M3 7a2 2 0 0 1 2-2h4l2.5 2.5H19a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  practice: '<path d="M9 3h6m-5 0v6L4.5 18a2 2 0 0 0 1.7 3h11.6a2 2 0 0 0 1.7-3L14 9V3M7.5 14h9"/>',
  plus: '<path d="M12 5v14M5 12h14"/>', minus: '<path d="M5 12h14"/>', x: '<path d="m6 6 12 12M18 6 6 18"/>',
  square: '<rect x="5" y="5" width="14" height="14" rx="1.5"/>', down: '<path d="m6 9 6 6 6-6"/>', check: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
  undo: '<path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/>',
  external: '<path d="M14 4h6v6m0-6-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"/>',
  trash: '<path d="M4 7h16M9 7V4h6v3m3 0-1 12a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2L6 7m4 4v6m4-6v6"/>',
  settings: '<path d="M12.2 2h-.4a2 2 0 0 0-2 2v.2a2 2 0 0 1-1 1.7l-.4.3a2 2 0 0 1-2 0l-.2-.1a2 2 0 0 0-2.7.7l-.2.4a2 2 0 0 0 .7 2.7l.2.1a2 2 0 0 1 1 1.7v.5a2 2 0 0 1-1 1.8l-.2.1a2 2 0 0 0-.7 2.7l.2.4a2 2 0 0 0 2.7.7l.2-.1a2 2 0 0 1 2 0l.4.3a2 2 0 0 1 1 1.7v.2a2 2 0 0 0 2 2h.4a2 2 0 0 0 2-2v-.2a2 2 0 0 1 1-1.7l.4-.3a2 2 0 0 1 2 0l.2.1a2 2 0 0 0 2.7-.7l.2-.4a2 2 0 0 0-.7-2.7l-.2-.1a2 2 0 0 1-1-1.8v-.5a2 2 0 0 1 1-1.7l.2-.1a2 2 0 0 0 .7-2.7l-.2-.4a2 2 0 0 0-2.7-.7l-.2.1a2 2 0 0 1-2 0l-.4-.3a2 2 0 0 1-1-1.7V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>',
  sliders: '<path d="M4 7h9m5 0h2M4 17h2m5 0h9"/><circle cx="15.5" cy="7" r="2.5"/><circle cx="8.5" cy="17" r="2.5"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 3v1.5m0 15V21m9-9h-1.5m-15 0H3m15.4-6.4-1.1 1.1M6.7 17.3l-1.1 1.1m12.8 0-1.1-1.1M6.7 6.7 5.6 5.6"/>',
  keyboard: '<rect x="2.5" y="6" width="19" height="12" rx="2.5"/><path d="M6.5 10h.01m3.65 0h.01m3.65 0h.01m3.65 0h.01M8 14h8"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5m0-8.2v.1"/>',
  play: '<path d="M8 5.5v13l10.5-6.5z" fill="currentColor"/>', pause: '<path d="M8.5 6v12m7-12v12" stroke-width="3"/>',
  sound: '<path d="M11 5 6.5 9H3v6h3.5l4.5 4zM15.5 9a4 4 0 0 1 0 6m2.7-8.7a8 8 0 0 1 0 11.4"/>', muted: '<path d="M11 5 6.5 9H3v6h3.5l4.5 4zM16 9.5l5 5m0-5-5 5"/>',
};
function paint(svg, name) {
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  svg.innerHTML = ICONS[name];
  return svg;
}
const icon = (name) => paint(document.createElementNS('http://www.w3.org/2000/svg', 'svg'), name);
for (const svg of document.querySelectorAll('svg[data-icon]')) paint(svg, svg.dataset.icon);

async function call(name, body = {}) {
  const response = await fetch(`/api/${name}`, { method: 'POST', body: JSON.stringify(body) });
  const data = await response.json();
  if (!response.ok) throw new Error(data.error);
  return data;
}
const size = (n) => {
  if (n < 1000) return `${n} bytes`;
  for (const unit of ['KB', 'MB', 'GB', 'TB']) { n /= 1000; if (n < 999.5 || unit === 'TB') return `${n < 10 ? n.toFixed(1) : Math.round(n)} ${unit}`; }
};
const sum = (files) => files.reduce((n, f) => n + f.size, 0);
const day = (ms) => new Date(ms).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' });
const clock = (s) => (Number.isFinite(s) ? `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}` : '0:00');
const count = (n) => `${n.toLocaleString()} ${n === 1 ? 'file' : 'files'}`;

const KINDS = { all: 'All', image: 'Photos', video: 'Videos', audio: 'Sounds', document: 'Documents', other: 'Other' };
const PAPERS = new Set(['pdf', 'text', 'word', 'slides', 'sheet', 'odf', 'book', 'old office']);
const group = (file) => (PAPERS.has(file.kind) ? 'document' : KINDS[file.kind] ? file.kind : 'other');
// Equal files fall back to their id, so the order is always the same.
const SORTS = { size: (a, b) => b.size - a.size || a.id - b.id, old: (a, b) => a.mtime - b.mtime || a.id - b.id, new: (a, b) => b.mtime - a.mtime || a.id - b.id };

// Each folder keeps its own place: { sid, name, path, files, queue, history, filter, at }.
// The queue always stays in the chosen order. Only `at`, the file on the card, moves through it.
// Switching folders and coming back loses nothing, and undo still works.
const opened = new Map(); // path -> folder state
let session = null;       // folder on screen
let places = [];          // standard folders for the left column
let demoPath = null;
let added = JSON.parse(localStorage.getItem('added') || '[]');
let locked = false;       // true while an undo is running
const silent = { video: true, audio: false }; // videos start silent until the user turns sound on
const prefs = { practice: true, hide: '', volume: 1, strip: 115, updates: true }; // hide: preview types that are off, such as 'pdf,word'; volume 0 to 1, strip height in pixels
try {
  const saved = JSON.parse(localStorage.getItem('prefs')) ?? {};
  for (const name in prefs) if (typeof saved[name] === typeof prefs[name]) prefs[name] = saved[name];
  prefs.volume = Math.min(1, Math.max(0.01, prefs.volume));
} catch {}
const savePrefs = () => localStorage.setItem('prefs', JSON.stringify(prefs));
let player = null;        // { media, toggle(), seekBy(), mute() } for the current card
let toastTimer;
const EASE = 'cubic-bezier(.23, 1, .32, 1)';
const calm = matchMedia('(prefers-reduced-motion: reduce)');

const queued = () => (session ? session.queue.filter((f) => session.filter === 'all' || group(f) === session.filter) : []);
/** The file on the card: where the user is in the line, or its start. */
const current = (line = queued()) => (line.includes(session?.at) ? session.at : line[0]);
/** Puts a file back at its own place in the order. */
const rejoin = (state, file) => { state.queue = [...state.queue, file].sort(SORTS[$('order').value]); };
const url = (path, file, extra = {}) => `/${path}?${new URLSearchParams({ sid: session.sid, id: file.id, ...extra })}`;
function toast(text) {
  clearTimeout(toastTimer);
  $('toast').textContent = text;
  toastTimer = setTimeout(() => ($('toast').textContent = ''), 6000);
}
function show(view) {
  for (const id of ['welcome', 'deck', 'done']) $(id).hidden = id !== view;
  $('reveal').disabled = view !== 'deck';
}

// ---- Left column ----
/** The moving highlight of a list of buttons. Call the result with the chosen row, or nothing to hide it. */
function makeFlow(list) {
  const drop = el('div', { className: 'flow still' });
  list.prepend(drop);
  let last = null, at = 0;
  return (row, name) => {
    if (!row) { drop.classList.remove('on'); last = null; return; }
    const top = row.offsetTop, end = [...list.children].findLast((c) => c !== drop && c.offsetHeight), tall = end.offsetTop + end.offsetHeight; // not scrollHeight: the highlight itself counts there
    // Glide only to another choice. If the list itself changed, stay glued to the row.
    drop.classList.toggle('still', last === null || last === name);
    drop.classList.toggle('up', top < at);
    if (last === null) drop.getBoundingClientRect(); // so it appears in place instead of sliding in
    drop.style.setProperty('--tall', `${tall}px`);
    drop.style.setProperty('--from', `${top}px`);
    drop.style.setProperty('--to', `${tall - top - row.offsetHeight}px`);
    drop.classList.add('on');
    last = name; at = top;
  };
}
const flow = makeFlow(document.querySelector('aside nav'));
let heading = null; // the folder being opened, so the highlight leaves at the click and not after the scan
const chosen = (path) => (heading ? heading.path === path : Boolean(session && path === session.path));
function folderRow({ label, path, count: total, symbol, onclick, onforget }) {
  const state = path && opened.get(path);
  const amount = state ? state.queue.length : total;
  const button = el('button', { title: path || label, onclick }, icon(symbol), el('b', { textContent: label }), el('i', { textContent: amount === undefined ? '' : amount.toLocaleString() }));
  button.setAttribute('aria-current', String(chosen(path)));
  const row = el('div', { className: 'folder' }, button);
  if (onforget) {
    const forget = el('button', { className: 'mini forget', title: 'Remove from this list. Files stay where they are.', onclick: onforget }, icon('x'));
    forget.setAttribute('aria-label', `Remove ${label} from this list`);
    row.append(forget);
  }
  return row;
}
function drawColumn() {
  $('places').replaceChildren(...places.map((p) => folderRow({ ...p, symbol: p.label.toLowerCase(), onclick: () => go(p.path) })));
  $('added').replaceChildren(...(added.length ? added.map((p) => folderRow({ ...p, symbol: 'folder', onclick: () => go(p.path), onforget: () => { added = added.filter((a) => a !== p); saveAdded(); } })) : [el('p', { className: 'none', textContent: 'Use + to add a folder.' })]));
  $('practice').replaceChildren(folderRow({ label: 'Demo files', path: demoPath, symbol: 'practice', onclick: () => (demoPath && session?.path !== demoPath && opened.get(demoPath)?.queue.length ? go(demoPath) : go(null, 'demo')) }));
  const row = document.querySelector('aside nav [aria-current=true]')?.parentElement;
  flow(row?.offsetHeight ? row : null, heading ? heading.path : session?.path);
  const all = [...opened.values()], past = all.flatMap((s) => s.history), deleted = past.filter((h) => h.action === 'delete');
  $('freed').textContent = deleted.length ? size(sum(deleted.map((h) => h.file))) : '0 MB';
  $('tally-deleted').textContent = `${deleted.length.toLocaleString()} deleted`;
  $('tally-kept').textContent = `${(past.length - deleted.length).toLocaleString()} kept`;
  $('sorted').style.transform = `scaleX(${session ? session.history.length / Math.max(1, session.history.length + session.queue.length) : 0})`;
  $('review').disabled = !deleted.length;
  $('undo').disabled = locked || !session?.history.length;
}
function saveAdded() { localStorage.setItem('added', JSON.stringify(added)); drawColumn(); }

/** Opens a folder, or returns to where the user left off. Choosing the current folder scans it again. */
let ticket = 0;
async function go(path, name = 'open') {
  if (locked) return false;
  const mine = ++ticket;
  const known = path && opened.get(path);
  heading = { path: name === 'demo' ? demoPath : path };
  drawColumn();
  try { return await openFolder(path, name, mine, known); }
  finally { if (mine === ticket) { heading = null; drawColumn(); } }
}
/** Asks before opening a folder that apps or programs use. Closing the window in any way means no. */
function confirmFolder({ name, path, warning }) {
  $('warning-title').textContent = `Open ${name}?`;
  $('warning-text').textContent = warning;
  $('warning-path').textContent = path;
  const box = $('warning');
  box.returnValue = '';
  box.showModal();
  return new Promise((answer) => { box.onclose = () => answer(box.returnValue === 'yes'); });
}
$('warning-no').onclick = () => $('warning').close();
$('warning-yes').onclick = () => $('warning').close('yes');
async function openFolder(path, name, mine, known) {
  if (known) await Promise.all(known.history.map((h) => h.request)); // so a new scan never lists a file on its way out
  if (mine !== ticket) return false;
  if (known && known !== session && known.queue.length) { session = known; enter(); return true; }
  try {
    let sure = Boolean(known?.sure); // one yes counts until the app closes
    let data = await call(name, { path, sure });
    if (data.warning) {
      if (mine !== ticket || !(await confirmFolder(data))) return false;
      sure = true;
      data = await call(name, { path, sure });
    }
    if (mine !== ticket) return false; // The user has already picked something else.
    const before = opened.get(data.path);
    // A new scan keeps the record of what was done, and leaves out files already marked as kept.
    const history = before?.history ?? [];
    const kept = new Set(history.filter((h) => h.action === 'keep').map((h) => `${h.file.name}|${h.file.mtime}`));
    const queue = data.files.filter((f) => !kept.has(`${f.name}|${f.mtime}`)).sort(SORTS[$('order').value]);
    if (name === 'demo') demoPath = data.path;
    session = Object.assign(before ?? { history, filter: 'all' }, { sid: data.sid, name: name === 'demo' ? 'Demo files' : data.name, path: data.path, files: data.files, queue, sure });
    if (!queue.some((f) => session.filter === 'all' || group(f) === session.filter)) session.filter = 'all';
    opened.set(data.path, session);
    enter();
    if (data.skipped) toast(`${count(data.skipped)} left out: hidden, system, linked or online-only.`);
    return data;
  } catch (e) { toast(e.message); return false; }
}
let shown = null; // folder last put on screen
function enter() {
  setPull(0);
  if (shown !== session && !calm.matches) $('deck').animate([{ opacity: 0, transform: 'translateY(8px)' }, { opacity: 1, transform: 'none' }], { duration: 220, easing: EASE });
  shown = session;
  $('folder-name').textContent = session.name;
  $('folder-name').title = session.path;
  render();
}
async function choose() {
  $('pick').disabled = $('add').disabled = true;
  try {
    const { path } = await call('pick');
    const data = path && (await go(path));
    if (data?.path && !places.some((p) => p.path === data.path) && data.path !== demoPath && !added.some((a) => a.path === data.path)) {
      added = [{ label: data.name, path: data.path }, ...added].slice(0, 8);
      saveAdded();
    }
  } catch (e) { toast(e.message); }
  $('pick').disabled = $('add').disabled = false;
}
$('pick').onclick = $('add').onclick = choose;

// ---- Order menu ----
const ORDERS = { new: 'Newest files', old: 'Oldest files', size: 'Biggest files' };
const menu = $('orders');
for (const [value, label] of Object.entries(ORDERS)) {
  const option = el('button', { value, tabIndex: -1, onclick: () => setOrder(value) }, el('span', { textContent: label }), icon('check'));
  option.setAttribute('role', 'option');
  option.onpointermove = () => { if (document.activeElement !== option) option.focus({ preventScroll: true }); };
  option.onfocus = () => menuFlow(option, value);
  menu.append(option);
}
const menuFlow = makeFlow(menu);
const options = [...menu.querySelectorAll('button')];
function openOrders() {
  for (const o of options) o.setAttribute('aria-selected', String(o.value === $('order').value));
  const box = $('order').getBoundingClientRect();
  menu.style.top = `${box.bottom + 6}px`;
  menu.style.right = `${innerWidth - box.right}px`;
  menuFlow(null); // starts on the current choice instead of sliding there
  menu.showPopover();
  options.find((o) => o.value === $('order').value).focus();
}
function setOrder(value) {
  const changed = value !== $('order').value;
  $('order').value = value;
  $('order-now').textContent = ORDERS[value];
  menu.hidePopover();
  $('order').blur(); // so the arrow keys go back to swiping
  if (!changed) return;
  for (const s of opened.values()) { s.queue.sort(SORTS[value]); s.at = null; }
  if (!$('deck').hidden) render();
}
// A press on the button first closes an open menu by itself. Remember that, so the click does not open it again.
let wasOpen = false;
$('order').onpointerdown = () => { wasOpen = menu.matches(':popover-open'); };
$('order').onclick = () => { if (!wasOpen) openOrders(); wasOpen = false; };
$('order').onkeydown = (e) => { if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); e.stopPropagation(); openOrders(); } };
menu.ontoggle = (e) => $('order').setAttribute('aria-expanded', String(e.newState === 'open'));
menu.onkeydown = (e) => {
  e.stopPropagation(); // keys here choose an order, not a fate
  const at = options.indexOf(document.activeElement);
  const to = { ArrowDown: Math.min(at + 1, options.length - 1), ArrowUp: Math.max(at - 1, 0), Home: 0, End: options.length - 1 }[e.key];
  if (to !== undefined) { e.preventDefault(); options[to].focus(); }
  if (e.key === 'Tab') { e.preventDefault(); menu.hidePopover(); }
};

// ---- Previews ----
async function decodeText(response) {
  const bytes = new Uint8Array(await response.arrayBuffer());
  if (bytes[0] === 0xff && bytes[1] === 0xfe) return new TextDecoder('utf-16le').decode(bytes);
  // Only the start of the file is sent, so the last character may be cut in half: stream mode allows that.
  try { return new TextDecoder('utf-8', { fatal: true }).decode(bytes, { stream: true }); }
  catch { return new TextDecoder('windows-1254').decode(bytes); }
}
/** Shows Windows' own thumbnail, or the file type icon when there is none. */
/** Every type with its own preview switch in Settings: name and examples. */
const PREVIEWS = {
  image: ['Photos', 'jpg, png, gif, webp'], video: ['Videos', 'mp4, webm, mov'], audio: ['Sounds', 'mp3, wav, flac'],
  pdf: ['PDF', 'pdf'], word: ['Word', 'docx, doc, rtf, odt'], slides: ['PowerPoint', 'pptx, ppt, odp'], sheet: ['Excel and tables', 'xlsx, xls, ods, csv'],
  text: ['Text and code', 'txt, json, html, and other files with plain text'], book: ['E-books', 'epub'], zip: ['Archives', 'zip, rar, 7z, tar'], font: ['Fonts', 'ttf, otf, woff'],
};
const BY_ENDING = { __proto__: null, csv: 'sheet', tsv: 'sheet', ods: 'sheet', xls: 'sheet', xlt: 'sheet', odp: 'slides', ppt: 'slides', pps: 'slides', odt: 'word', doc: 'word', dot: 'word', rtf: 'word', archive: 'zip' };
const previewType = (file) => BY_ENDING[file.name.split('.').pop().toLowerCase()] ?? BY_ENDING[file.kind] ?? (PREVIEWS[file.kind] ? file.kind : 'text');
const typesOff = new Set(prefs.hide.split(',').filter((type) => PREVIEWS[type]));
const hidden = (file) => typesOff.has(previewType(file));
async function shellPicture(view, file, px, note) {
  const response = await fetch(url('thumb', file, { px, icon: Number(hidden(file)) })).catch(() => null);
  if (!response?.ok) { view.append(el('p', { className: 'hint', textContent: 'No preview for this file.' })); return; }
  const src = URL.createObjectURL(await response.blob());
  const icon = response.status === 203;
  view.prepend(el('img', { src, alt: '', draggable: false, className: icon ? 'icon' : '', onload: () => URL.revokeObjectURL(src) }));
  if (icon || note) view.append(el('p', { className: 'hint', textContent: note || 'No preview for this type.' }));
}
/** The scrolling area of a preview that is longer than the card. */
function reader(view) {
  const area = el('div', { className: 'reader' });
  view.append(area);
  return area;
}
const showPaper = (view, text) => reader(view).append(el('article', { className: 'doc-paper' }, ...text.trim().split('\n').map((line) => el('p', { textContent: line || ' ' }))));
const showText = (view, text) => reader(view).append(el('pre', { textContent: text || 'This file is empty.' }));
/** Adds the other pages of a PDF. Each is drawn when it is about to scroll into view. */
async function showPages(pages, file, page) {
  const { count } = await call('pages', { sid: new URL(pages.firstChild.src).searchParams.get('sid') * 1, id: file.id }).catch(() => ({ count: 1 }));
  if (count < 2 || !pages.isConnected) return;
  const most = Math.min(count, 300), number = el('span', { className: 'page-number', textContent: `1 / ${count}` });
  pages.after(number);
  const near = new IntersectionObserver((seen) => { for (const s of seen) if (s.isIntersecting && s.target.dataset.src) { s.target.src = s.target.dataset.src; delete s.target.dataset.src; } }, { root: pages, rootMargin: '100%' });
  for (let n = 1; n < most; n++) { const next = page(n); next.dataset.src = next.src; next.removeAttribute('src'); pages.append(next); near.observe(next); }
  pages.onscroll = () => { number.textContent = `${Math.min(most, Math.round(pages.scrollTop / pages.clientHeight) + 1)} / ${count}`; };
}
function fillPreview(card, view, file) {
  const picture = (note) => shellPicture(view, file, 1024, note);
  if (hidden(file)) picture('Previews are off for this type. Turn them on in Settings.');
  else if (file.kind === 'image' && file.direct) {
    view.append(el('img', { src: url('raw', file), alt: '', draggable: false, onerror: (e) => { e.target.remove(); picture(); } }));
  } else if (file.kind === 'text') {
    const table = /\.(csv|tsv)$/i.test(file.name);
    fetch(url('raw', file)).then((r) => (r.ok ? decodeText(r) : Promise.reject())).then((t) => (table && t ? Office.csv(reader(view), t) : showText(view, t))).catch(() => picture());
  } else if (file.kind === 'pdf') {
    const pages = reader(view);
    const page = (n) => el('img', { src: url('page', file, { n }), alt: '', className: 'paper', draggable: false });
    const first = page(0);
    first.onerror = () => { pages.remove(); picture(); };
    first.onload = () => showPages(pages, file, page);
    pages.append(first);
  } else if (Office[file.kind] && file.direct) {
    const pages = reader(view);
    pages.classList.add('waiting');
    Office[file.kind](pages, url('raw', file), file.size, size)
      .then((done) => { if (done) card.addEventListener('gone', done, { once: true }); })
      .catch(() => { pages.remove(); picture('No preview. The file may be damaged or locked with a password.'); })
      .finally(() => pages.classList.remove('waiting'));
  } else if (file.kind === 'archive' || file.kind === 'old office' || file.kind === 'other') {
    fetch(url('peek', file)).then((r) => (r.ok ? decodeText(r) : Promise.reject()))
      .then((t) => (file.kind === 'archive' ? Office.archive(reader(view), t, size) : file.kind === 'old office' ? showPaper(view, t) : showText(view, t)))
      .catch(() => { view.querySelector('.reader')?.remove(); picture(); });
  } else if ((file.kind === 'video' || file.kind === 'audio') && file.direct) {
    addPlayer(card, view, file);
  } else picture(file.kind === 'video' ? 'This video type cannot be played here.' : undefined);
}
function addPlayer(card, view, file) {
  const video = file.kind === 'video';
  const media = el(file.kind, { src: url('raw', file), preload: 'metadata', playsInline: true, loop: video });
  const play = el('button', { title: 'Play or pause (Space)' }, icon('play'));
  play.setAttribute('aria-label', 'Play');
  const bar = el('i');
  const seek = el('div', { className: 'seek', title: 'Up and Down arrow keys skip 5 seconds' }, el('div', { className: 'track' }, bar));
  const time = el('span', { className: 'time', textContent: '0:00' });
  const sound = el('button', { title: 'Sound (M)' });
  const volume = el('input', { type: 'range', className: 'volume', min: 0, max: 100, title: 'Volume' });
  volume.setAttribute('aria-label', 'Volume');
  const row = el('div', { className: 'player' }, play, seek, time, sound, volume);
  view.append(media);
  view.after(row);

  let wave = null;
  /** Applies the shared volume and shows it. Muted reads as zero, and the volume from before comes back. */
  const label = () => {
    const off = silent[file.kind];
    media.muted = off;
    media.volume = prefs.volume ** 2; // the ear hears this as even steps
    sound.replaceChildren(icon(off ? 'muted' : 'sound'));
    sound.setAttribute('aria-label', off ? 'Unmute' : 'Mute');
    volume.value = off ? 0 : prefs.volume * 100;
    volume.style.setProperty('--full', volume.value / 100);
    volume.setAttribute('aria-valuetext', off ? 'Muted' : `${volume.value}%`);
  };
  const face = (name, text) => { play.replaceChildren(icon(name)); play.setAttribute('aria-label', text); };
  const progress = () => {
    const at = media.duration ? media.currentTime / media.duration : 0;
    bar.style.transform = `scaleX(${at})`;
    time.textContent = `${clock(media.currentTime)} / ${clock(media.duration)}`;
    if (wave) drawWave(wave, at);
  };
  const tick = () => { if (!media.isConnected) return; progress(); if (!media.paused) requestAnimationFrame(tick); };
  media.onplay = () => { face('pause', 'Pause'); tick(); };
  media.onpause = () => face('play', 'Play');
  media.onloadedmetadata = media.onseeked = progress;
  media.onended = progress;
  media.onerror = () => {
    media.remove(); row.remove();
    if (player?.media === media) player = null;
    shellPicture(view, file, 1024, video ? 'This video type cannot be played here.' : 'This sound type cannot be played here.');
  };
  const jump = (e) => {
    const box = seek.getBoundingClientRect();
    if (media.duration) media.currentTime = Math.min(1, Math.max(0, (e.clientX - box.left) / box.width)) * media.duration;
  };
  seek.onpointerdown = (e) => { e.stopPropagation(); seek.setPointerCapture(e.pointerId); jump(e); };
  seek.onpointermove = (e) => { if (seek.hasPointerCapture(e.pointerId)) jump(e); };
  play.onclick = () => (media.paused ? media.play().catch(() => {}) : media.pause());
  sound.onclick = () => { silent[file.kind] = !silent[file.kind]; label(); };
  volume.oninput = () => {
    silent[file.kind] = volume.value === '0';
    if (volume.value !== '0') prefs.volume = volume.value / 100;
    label();
  };
  volume.onchange = savePrefs;
  volume.onpointerup = () => volume.blur(); // so the arrow keys go back to swiping
  volume.onkeydown = (e) => { if (/^(Arrow|Page|Home|End)/.test(e.key)) e.stopPropagation(); }; // here they set the volume
  label();
  player = { media, draw: progress, toggle: play.onclick, mute: sound.onclick, seekBy: (s) => (media.currentTime = Math.max(0, Math.min(media.duration || 0, media.currentTime + s))) };
  if (video) media.play().catch(() => {});
  else if (file.size < 60e6) loadWave(view, file).then((w) => { wave = w; if (w) progress(); });
}
async function loadWave(view, file) {
  try {
    const bytes = await (await fetch(url('raw', file))).arrayBuffer();
    const sound = await new OfflineAudioContext(1, 1, 22050).decodeAudioData(bytes);
    const data = sound.getChannelData(0), bars = 110, step = Math.max(1, Math.floor(data.length / bars)), peaks = [];
    for (let b = 0; b < bars; b++) {
      let top = 0;
      for (let i = b * step, end = Math.min(data.length, i + step), hop = Math.max(1, step >> 9); i < end; i += hop) top = Math.max(top, Math.abs(data[i]));
      peaks.push(top);
    }
    const max = Math.max(...peaks) || 1;
    const canvas = el('canvas');
    view.append(canvas);
    return { canvas, peaks: peaks.map((p) => p / max) };
  } catch { view.append(el('p', { className: 'hint', textContent: 'Press Play to listen.' })); return null; }
}
function drawWave({ canvas, peaks }, at) {
  const ratio = devicePixelRatio, w = canvas.clientWidth * ratio, h = canvas.clientHeight * ratio;
  if (canvas.width !== Math.round(w) || canvas.height !== Math.round(h)) { canvas.width = w; canvas.height = h; }
  const g = canvas.getContext('2d'), style = getComputedStyle(document.documentElement), gap = w / peaks.length;
  g.clearRect(0, 0, w, h);
  peaks.forEach((p, i) => {
    g.fillStyle = style.getPropertyValue(i / peaks.length < at ? '--accent' : '--wave');
    const tall = Math.max(gap * 0.6, p * h);
    g.beginPath();
    g.roundRect(i * gap, (h - tall) / 2, gap * 0.6, tall, gap * 0.3);
    g.fill();
  });
}
/** Lets go of the file so Windows can move it. */
function stopPlayer() {
  topCard()?.dispatchEvent(new Event('gone'));
  if (!player) return;
  const { media } = player;
  player = null;
  media.onerror = null;
  media.pause();
  media.removeAttribute('src');
  media.load();
}

// ---- Cards ----
const typeName = (file) => (/\.([^.]{1,8})$/.exec(file.name)?.[1].toUpperCase() ?? 'No') + ' file';
function makeCard(file) {
  const view = el('div', { className: 'view' });
  const card = el('article', { className: 'card' }, view,
    el('div', { className: 'about' }, el('h3', { textContent: file.name, title: file.name }),
      el('p', {}, el('span', { textContent: size(file.size) }), el('span', { textContent: day(file.mtime) }), el('span', { textContent: typeName(file) }))),
    el('div', { className: 'stamp bin', textContent: 'Delete' }), el('div', { className: 'stamp keep', textContent: 'Keep' }));
  card.dataset.id = file.id;
  fillPreview(card, view, file);
  enableDrag(card);
  return card;
}
const topCard = () => $('stack').querySelector('.card:not(.leaving)');
const tints = [document.querySelector('.tint.bin'), document.querySelector('.tint.keep')];
/** Shows which way the card is heading. Sets opacity on each element directly, so a drag never restyles the page. */
function setPull(x, card = topCard()) {
  const bin = Math.min(1, Math.max(0, -x)), keep = Math.min(1, Math.max(0, x));
  tints[0].style.opacity = bin;
  tints[1].style.opacity = keep;
  if (!card) return;
  card.querySelector('.stamp.bin').style.opacity = bin;
  card.querySelector('.stamp.keep').style.opacity = keep;
}
const tiles = new Map(); // kept between cards so thumbnails do not reload
function tile(file) {
  if (tiles.has(file)) return tiles.get(file);
  const img = el('img', { alt: '', draggable: false });
  const owner = session;
  const button = el('button', { title: `Jump to ${file.name}`, onclick: () => {
    if (locked || session !== owner) return;
    session.at = file;
    button.blur();
    render();
  } }, img, el('span', { textContent: file.name }));
  let sharp = 0; // size of the picture asked for so far
  /** Loads the thumbnail, or a sharper one when the strip has grown. */
  button.load = async (px) => {
    if (px <= sharp || session !== owner) return;
    sharp = px;
    const small = () => fetch(url('thumb', file, { px, icon: Number(hidden(file)) }));
    try {
      // Windows often has only an app icon for a PDF, so draw its first page instead.
      const pdf = file.kind === 'pdf' && !hidden(file);
      let r = pdf ? await fetch(url('page', file, { px: Math.max(px, 320) })) : await small();
      if (!r.ok && pdf) r = await small();
      if (!r.ok) return;
      const src = URL.createObjectURL(await r.blob());
      if (px !== sharp) return URL.revokeObjectURL(src);
      img.className = r.status === 203 ? 'icon' : file.kind === 'pdf' ? 'sheet' : '';
      img.onload = () => URL.revokeObjectURL(src);
      img.src = src;
    } catch {}
  };
  if (tiles.size > 400) for (const [key, node] of tiles) if (!node.isConnected) { tiles.delete(key); if (tiles.size <= 300) break; }
  tiles.set(file, button);
  return button;
}

// ---- Up next ----
// Holds every file that is left, in order, with the one on the card marked. But only the tiles in view exist, so a folder with thousands of files stays quick.
const strip = $('next'), rail = $('rail'), divider = $('divider');
const STRIP = { usual: 115, least: 88, card: 280 }; // pixels; card is what always stays free for the file on top
const GAP = 8;
const clamp = (n, low, high) => Math.min(high, Math.max(low, n));
let ahead = [], pitch = 0, loading;
function drawStrip(moving = false) {
  const from = Math.max(0, Math.floor(strip.scrollLeft / pitch) - 2), to = Math.ceil((strip.scrollLeft + strip.clientWidth) / pitch) + 2;
  const nodes = ahead.slice(from, to).map((file, i) => {
    const node = tile(file);
    node.style.width = `${pitch - GAP}px`;
    node.style.left = `${(from + i) * pitch}px`;
    node.setAttribute('aria-current', String(file === session.at));
    return node;
  });
  // Only touch what changed, so a tile keeps its focus and hover while the strip moves.
  const keep = new Set(nodes);
  for (const node of [...rail.children]) if (!keep.has(node)) node.remove();
  nodes.forEach((node, i) => { if (rail.children[i] !== node) rail.insertBefore(node, rail.children[i] ?? null); });
  strip.style.setProperty('--before', `${Math.min(28, strip.scrollLeft)}px`);
  strip.style.setProperty('--after', `${clamp(strip.scrollWidth - strip.clientWidth - strip.scrollLeft, 0, 28)}px`);
  const load = () => { for (const node of rail.children) node.load((pitch - GAP) * devicePixelRatio > 240 ? 640 : 192); };
  // Tiles that only fly past do not ask Windows for a thumbnail.
  clearTimeout(loading);
  if (moving) loading = setTimeout(load, 90); else load();
}
const stripRoom = () => Math.max(STRIP.least, $('deck').clientHeight - document.querySelector('#deck .heading').offsetHeight - STRIP.card);
const stripHeight = () => Math.round(clamp(prefs.strip, STRIP.least, stripRoom()));
/** Gives the strip its height. Tiles grow with it. */
function sizeStrip(moving = false) {
  const tall = stripHeight(), before = pitch;
  strip.style.height = `${tall}px`;
  pitch = Math.round(112 + (tall - STRIP.usual) * 1.3) + GAP;
  rail.style.width = `${Math.max(0, ahead.length * pitch - GAP)}px`;
  if (before && before !== pitch) { aim = null; strip.scrollLeft *= pitch / before; }
  $('toast').style.setProperty('--strip', `${tall}px`);
  for (const t of tints) t.style.bottom = `${-tall - 24}px`;
  divider.setAttribute('aria-valuemin', STRIP.least);
  divider.setAttribute('aria-valuemax', Math.round(stripRoom()));
  divider.setAttribute('aria-valuenow', tall);
  drawStrip(moving);
  player?.draw();
}
// The wheel moves the strip sideways. It eases toward the target, and more turns just move the target.
let aim = null, gliding = false;
strip.onwheel = (e) => {
  if (e.ctrlKey || e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) { aim = null; return; } // already sideways
  e.preventDefault();
  const step = e.deltaMode ? Math.sign(e.deltaY) * 100 : e.deltaY;
  const speed = Math.abs(step) >= 100 ? (pitch * 2) / 100 : 1; // a wheel notch is two files, a touchpad is exact
  slide((aim ?? strip.scrollLeft) + step * speed);
};
function slide(to) {
  aim = clamp(to, 0, strip.scrollWidth - strip.clientWidth);
  if (calm.matches) { strip.scrollLeft = aim; aim = null; return; }
  if (gliding) return;
  gliding = true;
  let at = strip.scrollLeft, then = performance.now();
  requestAnimationFrame(function glide(now) {
    if (aim === null) { gliding = false; return; }
    at += (aim - at) * (1 - Math.exp(-Math.max(0, now - then) / 70));
    then = now;
    const done = Math.abs(aim - at) < 0.5;
    strip.scrollLeft = done ? aim : at;
    if (done) { aim = null; gliding = false; } else requestAnimationFrame(glide);
  });
};
strip.onscroll = () => drawStrip(true);
function setStrip(tall, moving) { prefs.strip = clamp(tall, STRIP.least, stripRoom()); sizeStrip(moving); }
let pull = null; // { id, y, tall } while the line is held
divider.onpointerdown = (e) => {
  if (e.button || !e.isPrimary) return;
  e.preventDefault(); // no focus, so the arrow keys keep working on the file
  pull = { id: e.pointerId, y: e.clientY, tall: stripHeight() };
  divider.setPointerCapture(e.pointerId);
};
divider.onpointermove = (e) => { if (e.pointerId === pull?.id && e.clientY !== pull.y) setStrip(pull.tall + pull.y - e.clientY, true); };
divider.onpointerup = divider.onpointercancel = divider.onlostpointercapture = (e) => { if (e.pointerId === pull?.id) { pull = null; savePrefs(); } };
divider.ondblclick = () => { setStrip(STRIP.usual); savePrefs(); };
divider.onkeydown = (e) => {
  const to = { ArrowUp: stripHeight() + 16, ArrowDown: stripHeight() - 16, Home: STRIP.least, End: stripRoom() }[e.key];
  if (to === undefined) return;
  e.preventDefault(); e.stopPropagation();
  setStrip(to); savePrefs();
};
let stripOf = null, mark = null, spot = -1; // what the strip was last drawn for: list, file on the card, its place
/** Draws the line of files. The file on the card goes to the left end, so what follows it is in view. */
function drawAhead(line) {
  ahead = line;
  sizeStrip();
  const now = [session.path, session.filter, $('order').value].join('|');
  const at = line.indexOf(session.at), to = at ? at * pitch - 40 : 0; // 40 leaves a glimpse of the file before
  if (now !== stripOf) { aim = null; strip.scrollLeft = to; drawStrip(); }
  else if (session.at !== mark || at !== spot) slide(to);
  stripOf = now; mark = session.at; spot = at;
}
function drawBars(line) {
  $('left').textContent = `${count(line.length)} left, ${size(sum(line))}`;
  const left = Object.groupBy(session.queue, group);
  const present = new Set(session.files.map(group));
  $('kinds').replaceChildren(...Object.entries(KINDS).filter(([k]) => k === 'all' || present.has(k)).map(([k, label]) => {
    const n = k === 'all' ? session.queue.length : left[k]?.length ?? 0;
    const button = el('button', { disabled: !n, onclick: () => { if (locked) return; session.filter = k; render(); } }, label, el('i', { textContent: n.toLocaleString() }));
    button.setAttribute('aria-pressed', String(session.filter === k));
    return button;
  }));
  drawAhead(line);
  drawColumn();
}
function render() {
  let line = queued();
  if (!line.length && session.queue.length) {
    toast(`No ${KINDS[session.filter].toLowerCase()} left here. Showing all files.`);
    session.filter = 'all';
    line = queued();
  }
  if (!line.length) return review();
  show('deck');
  setPull(0);
  const file = session.at = current(line), card = topCard();
  if (card?.dataset.id !== String(file.id)) {
    stopPlayer();
    card?.remove();
    $('stack').prepend(makeCard(file));
    const next = line[line.indexOf(file) + 1];
    if (next?.kind === 'image' && next.direct && !hidden(next)) new Image().src = url('raw', next);
  }
  drawBars(line);
}

// While the pointer is down the card follows it exactly. After release, speed and distance decide.
const FLICK = 0.6; // pixels per millisecond
const place = (x) => `translateX(${x}px) rotate(${x / 50}deg)`;
function enableDrag(card) {
  let grab = null; // { id, x: pointer minus card offset, at, v, t }
  const threshold = () => Math.min(140, $('stack').clientWidth * 0.28);
  card.onpointerdown = (e) => {
    if (grab || e.button || !e.isPrimary || e.target.closest('button, input') || locked) return;
    if (e.target.matches('.reader') && (e.offsetX > e.target.clientWidth || e.offsetY > e.target.clientHeight)) return; // its scroll bar
    // The card may still be gliding back. Pick it up from where it is on screen.
    const offset = new DOMMatrix(getComputedStyle(card).transform).m41;
    for (const a of card.getAnimations()) a.cancel();
    card.style.transform = place(offset);
    grab = { id: e.pointerId, x: e.clientX - offset, at: offset, v: 0, t: performance.now() };
    card.setPointerCapture(e.pointerId);
  };
  card.onpointermove = (e) => {
    if (e.pointerId !== grab?.id) return;
    const x = e.clientX - grab.x, now = performance.now();
    if (x === grab.at) return;
    grab.v = (x - grab.at) / Math.max(now - grab.t, 8);
    grab.at = x;
    grab.t = now;
    card.style.transform = place(x);
    setPull(x / threshold(), card);
  };
  const back = () => {
    const from = card.style.transform;
    grab = null;
    card.style.transform = '';
    setPull(0, card);
    card.animate([{ transform: from }, { transform: 'none' }], { duration: calm.matches ? 0 : 260, easing: EASE });
  };
  card.onpointerup = (e) => {
    if (e.pointerId !== grab?.id) return;
    const { at: x, t, v } = grab;
    const speed = performance.now() - t > 50 ? 0 : v; // a pointer that rested has no speed
    const along = speed * Math.sign(x);
    const go = along > -0.2 && (Math.abs(x) >= threshold() || (along > FLICK && Math.abs(x) > 40));
    if (!go || locked) return back();
    grab = null;
    decide(x < 0 ? 'delete' : 'keep', Math.abs(speed));
  };
  card.onpointercancel = (e) => { if (e.pointerId === grab?.id) back(); };
}
function throwCard(action, speed) {
  stopPlayer();
  const card = topCard();
  if (!card) return;
  const side = action === 'delete' ? -1 : 1;
  const from = new DOMMatrix(getComputedStyle(card).transform).m41;
  const to = side * (document.querySelector('main').clientWidth / 2 + card.clientWidth / 2 + 60);
  setPull(side, card);
  card.classList.add('leaving');
  // Leaves at the speed it was thrown, within sensible limits. Never holds up the next card.
  const duration = calm.matches ? 0 : speed ? Math.min(300, Math.max(150, (Math.abs(to - from) / speed) * 1.6)) : 240;
  card.animate([{ transform: place(from) }, { transform: place(to) }], { duration, easing: speed ? 'cubic-bezier(.3, .6, .6, 1)' : 'ease-out', fill: 'forwards' }).finished.finally(() => card.remove());
}
function decide(action, speed = 0) {
  if (locked || $('deck').hidden) return;
  const line = queued(), file = current(line);
  if (!file) return;
  const home = session;
  home.at = line[line.indexOf(file) + 1] ?? null; // after the last file, back to any that were skipped
  home.queue = home.queue.filter((f) => f !== file);
  const entry = { file, action, home, sid: home.sid };
  home.history.push(entry);
  throwCard(action, speed);
  if (action === 'delete') {
    entry.request = call('delete', { sid: entry.sid, id: file.id }).then(() => true, (e) => {
      home.history = home.history.filter((h) => h !== entry);
      toast(`${file.name} was not deleted. ${e.message}`);
      if (home.sid === entry.sid) rejoin(home, file);
      if (session === home && !$('deck').hidden) drawBars(queued());
      else if (!$('done').hidden) review(); else drawColumn();
      return false;
    });
  }
  render();
}
async function putBack(entry) {
  if (entry.action === 'delete') {
    if (!(await entry.request)) return false;
    await call('undo', { sid: entry.sid, id: entry.file.id });
  }
  entry.home.history = entry.home.history.filter((h) => h !== entry);
  return true;
}
async function undo() {
  if (locked || !session?.history.length) return;
  locked = true;
  drawColumn();
  const entry = session.history.at(-1);
  let restored = false;
  try { restored = await putBack(entry); } catch (e) { toast(`${entry.file.name} was not put back. ${e.message}`); }
  locked = false;
  if (!restored) return drawColumn();
  if (entry.sid === session.sid) {
    rejoin(session, entry.file);
    session.at = entry.file;
    if (session.filter !== 'all' && session.filter !== group(entry.file)) session.filter = 'all';
    render();
  } else go(session.path); // The folder was scanned again since. Scan once more so the file shows up.
}

// ---- Review ----
function review() {
  stopPlayer();
  topCard()?.remove();
  show('done');
  const deleted = [...opened.values()].flatMap((s) => s.history).filter((h) => h.action === 'delete');
  const finished = session && !session.queue.length;
  $('done-title').textContent = finished ? `${session.name}: all sorted` : 'Deleted files';
  $('done-text').textContent = deleted.length ? `${count(deleted.length)} in the Recycle Bin, ${size(sum(deleted.map((h) => h.file)))}. Empty the bin to free up the space.` : finished && !session.files.length ? 'No files here. Files inside its subfolders are not shown.' : 'Nothing was deleted.';
  $('resume').hidden = !session?.queue.length;
  $('deleted').replaceChildren(...deleted.reverse().map((entry) => {
    const button = el('button', { className: 'plain', textContent: 'Put back' });
    button.setAttribute('aria-label', `Put back ${entry.file.name}`);
    button.onclick = async () => {
      if (locked) return;
      button.disabled = true;
      try {
        if (await putBack(entry)) {
          // The file is in its folder again, so it goes back to its place in the line.
          if (entry.sid === entry.home.sid && !entry.home.queue.includes(entry.file)) rejoin(entry.home, entry.file);
          if (!$('deck').hidden) return drawBars(queued());
        }
        if (!$('done').hidden) review(); else drawColumn();
      }
      catch (e) { button.disabled = false; toast(`${entry.file.name} was not put back. ${e.message}`); }
    };
    return el('li', {}, el('div', {}, el('b', { textContent: entry.file.name, title: entry.file.name }), el('small', { textContent: `${size(entry.file.size)}, from ${entry.home.name}` })), button);
  }));
  drawColumn();
}

$('delete').onclick = () => decide('delete');
$('keep').onclick = () => decide('keep');
$('undo').onclick = undo;
$('review').onclick = () => { if (!locked) review(); };
$('resume').onclick = render;
$('reveal').onclick = () => { const f = current(); if (f) call('reveal', { sid: session.sid, id: f.id }).catch((e) => toast(e.message)); };

// ---- Settings ----
const settings = $('settings');
function openSettings() { settings.showModal(); pageFlow(settings.querySelector('nav [aria-current=true]').parentElement, 'open'); }
const pageFlow = makeFlow(settings.querySelector('nav'));
$('open-settings').onclick = openSettings;
$('close-settings').onclick = () => settings.close();
// Only a press that starts on the dimmed area closes it, so a drag that ends there does not.
settings.onpointerdown = (e) => {
  const b = settings.getBoundingClientRect();
  if (e.target === settings && (e.clientX < b.left || e.clientX > b.right || e.clientY < b.top || e.clientY > b.bottom)) settings.close();
};
for (const button of settings.querySelectorAll('[data-page]')) button.onclick = () => {
  for (const b of settings.querySelectorAll('[data-page]')) {
    b.setAttribute('aria-current', String(b === button));
    $(`page-${b.dataset.page}`).hidden = b !== button;
  }
  pageFlow(button.parentElement, button.dataset.page);
};
/** Changes the look and remembers it. The whole window fades at once instead of each part on its own. */
function setLook(change, fade = true) {
  Object.assign(look, change);
  localStorage.setItem('look', JSON.stringify(look));
  const paintLook = () => { applyLook(); player?.draw(); };
  if (fade && !calm.matches) document.startViewTransition(paintLook); else paintLook();
}
systemDark.onchange = () => { if (look.mode === 'system') setLook({}); };
function showPractice() { $('practice-title').hidden = $('practice').hidden = !prefs.practice; drawColumn(); }
/** Turns the previews of these types on or off, and redraws only the files it affects. */
function setPreviews(types, on) {
  const changed = new Set(types.filter((type) => typesOff.has(type) === on));
  for (const type of changed) if (on) typesOff.delete(type); else typesOff.add(type);
  prefs.hide = [...typesOff].join();
  savePrefs();
  showSwitches();
  for (const file of [...tiles.keys()]) if (changed.has(previewType(file))) tiles.delete(file);
  if (!session || $('deck').hidden) return;
  if (session.at && changed.has(previewType(session.at))) { stopPlayer(); topCard()?.remove(); }
  render();
}
const switches = Object.entries(PREVIEWS).map(([type, [name, examples]]) => {
  const input = el('input', { type: 'checkbox', onchange: () => setPreviews([type], input.checked) });
  input.setAttribute('role', 'switch');
  input.dataset.type = type;
  $('types').append(el('label', {}, el('span', {}, el('b', { textContent: name }), el('small', { textContent: examples })), input));
  return input;
});
/** The switch at the top is on while any type is on. */
function showSwitches() {
  for (const input of switches) input.checked = !typesOff.has(input.dataset.type);
  $('show-previews').checked = typesOff.size < switches.length;
}
$('show-previews').onchange = (e) => setPreviews(Object.keys(PREVIEWS), e.target.checked);
showSwitches();
$('show-practice').checked = prefs.practice;
$('show-practice').onchange = (e) => { prefs.practice = e.target.checked; savePrefs(); showPractice(); };
const miniApp = (theme) => { const node = el('div', { className: 'mini-app' }, el('div'), el('div')); node.dataset.theme = theme; return node; };
for (const [mode, label, ...themes] of [['light', 'Light', 'light'], ['dark', 'Dark', 'dark'], ['system', 'Same as Windows', 'light', 'dark']]) {
  $('modes').append(el('label', {}, el('input', { type: 'radio', name: 'mode', checked: look.mode === mode, onchange: () => setLook({ mode }) }), el('div', { className: 'sample' }, ...themes.map(miniApp)), el('span', { textContent: label })));
}
for (const [accent, [label, color]] of Object.entries({ ...ACCENTS, custom: ['Custom', look.custom] })) {
  const dot = el('i', {}, icon('check'));
  dot.style.setProperty('--dot', color);
  const radio = el('input', { type: 'radio', name: 'accent', checked: look.accent === accent, onchange: () => setLook({ accent }) });
  const swatch = el('label', {}, radio, dot, label);
  if (accent === 'custom') {
    swatch.className = 'custom';
    const picker = el('input', { type: 'color', value: color, title: 'Choose a color' });
    picker.setAttribute('aria-label', 'Choose a custom accent color');
    picker.onclick = () => { if (!radio.checked) { radio.checked = true; setLook({ accent }); } };
    picker.oninput = () => { dot.style.setProperty('--dot', picker.value); radio.checked = true; setLook({ accent, custom: picker.value }, false); };
    swatch.append(picker);
  }
  $('accents').append(swatch);
}

// ---- Window ----
const tell = (message) => window.ipc?.postMessage(message);
// The wheel and the scroll keys move the open settings page from anywhere in the window, not only from above the page itself.
const openPage = () => settings.querySelector('.page:not([hidden])');
settings.addEventListener('wheel', (e) => {
  if (e.ctrlKey || e.target.closest('.page')) return;
  openPage().scrollBy({ top: e.deltaMode ? e.deltaY * 40 : e.deltaY, behavior: calm.matches ? 'auto' : 'smooth' });
}, { passive: true });
settings.addEventListener('keydown', (e) => {
  const page = openPage(), step = { ArrowDown: 90, ArrowUp: -90, PageDown: page.clientHeight * .9, PageUp: page.clientHeight * -.9, Home: -page.scrollHeight, End: page.scrollHeight }[e.key];
  if (!step || e.ctrlKey || e.altKey || e.target.matches('input:not([type=checkbox])')) return; // the theme choices use the arrow keys themselves
  e.preventDefault();
  page.scrollBy({ top: step, behavior: calm.matches || e.repeat ? 'auto' : 'smooth' });
});
$('author').onclick = (e) => { e.preventDefault(); tell('author'); };

// ---- Updates ----
// 'offer' asks, 'loading' downloads while the user goes on, 'restarting' swaps the program, 'failed' says why not.
const LATER = 24 * 60 * 60 * 1000;
const update = { version: null, state: null };
let thisVersion = '';
function showUpdate(state, text) {
  update.state = state;
  $('update').hidden = !state;
  if (!state) return;
  $('update').dataset.state = state;
  $('update-title').textContent = { offer: 'Update available', loading: 'Downloading', restarting: 'Restarting', failed: 'Update failed', blocked: 'Update failed' }[state];
  $('update-text').textContent = text;
  $('update-now').textContent = { failed: 'Try again', blocked: 'Download' }[state] ?? 'Update now';
  $('update-now').disabled = $('update-later').disabled = state === 'loading' || state === 'restarting';
}
const putOff = () => { try { const later = JSON.parse(localStorage.getItem('later')); return later.version === update.version && Date.now() < later.until; } catch { return false; } };
/** Looks for a newer version. Without `asked`, it stays silent unless there is one to offer. */
async function checkUpdates(asked = false) {
  if (update.state && update.state !== 'offer') return;
  const button = $('check-updates');
  button.disabled = true;
  if (asked) button.textContent = 'Checking';
  try {
    const { version } = await call('update_check');
    if (update.state && update.state !== 'offer') return; // the user pressed Update now in the meantime
    update.version = version;
    if (update.version && (asked || !putOff())) showUpdate('offer', `Version ${update.version} is ready.`);
    if (asked && update.version) settings.close();
    if (asked) $('version').textContent = thisVersion;
    button.textContent = asked && !update.version ? 'You have the latest version' : 'Check for updates';
  } catch (e) { button.textContent = 'Check for updates'; if (asked) $('version').textContent = e.message; }
  finally { button.disabled = false; }
}
async function runUpdate() {
  if (update.state === 'blocked') return tell('release');
  showUpdate('loading', `Version ${update.version}. You can keep going.`);
  const draw = (done) => { $('update-bar').style.transform = `scaleX(${done})`; };
  draw(0);
  const timer = setInterval(() => call('update_progress').then(({ done }) => draw(done)).catch(() => {}), 120);
  try { await call('update_download'); } catch (e) { return showUpdate('failed', e.message); } finally { clearInterval(timer); }
  draw(1);
  showUpdate('restarting', 'You will be back in a moment.');
  locked = true; // no more deletes, and the ones under way finish first
  document.body.inert = true;
  await Promise.all([...opened.values()].flatMap((s) => s.history.map((h) => h.request)));
  const kept = session?.history.filter((h) => h.action === 'keep').map((h) => h.file) ?? [];
  const place = session && { path: session.path, demo: session.path === demoPath, name: session.name, sure: Boolean(session.sure), filter: session.filter, order: $('order').value, at: session.at?.name, kept, review: !$('done').hidden };
  await call('resume_save', { version: update.version, place }).catch(() => {});
  tell('restart');
}
/** Called by the app when the new program could not be put in place. */
function updateFailed(text) {
  call('resume').catch(() => {}); // forgets the saved place, which only counts after a restart
  locked = false;
  document.body.inert = false;
  showUpdate('blocked', `${text} You can download it from the website instead.`);
}
/** After an update, goes back to the folder and file the user was on. */
async function resume() {
  const { saved } = await call('resume');
  if (!saved) return;
  const place = saved.place;
  if (place) {
    if (ORDERS[place.order]) setOrder(place.order);
    const before = { history: [], filter: place.filter, sure: place.sure, queue: [], name: place.name };
    before.history = place.kept.map((file) => ({ file, action: 'keep', home: before }));
    if (place.demo) demoPath = place.path;
    opened.set(place.path, before);
    if (await go(place.path, place.demo ? 'demo' : 'open')) {
      session.at = session.queue.find((f) => f.name === place.at) ?? session.at;
      render();
    } else opened.delete(place.path);
  }
  toast(`Updated to version ${saved.version}.`);
}
$('update-now').onclick = runUpdate;
$('update-later').onclick = () => { localStorage.setItem('later', JSON.stringify({ version: update.version, until: Date.now() + LATER })); showUpdate(null); };
$('update-news').onclick = () => tell('release');
$('check-updates').onclick = () => checkUpdates(true);
$('show-updates').checked = prefs.updates;
$('show-updates').onchange = (e) => { prefs.updates = e.target.checked; savePrefs(); if (prefs.updates) checkUpdates(); else if (update.state === 'offer') showUpdate(null); };
setTimeout(() => { if (prefs.updates) checkUpdates(); }, 1500);
setInterval(() => { if (prefs.updates) checkUpdates(); }, LATER / 4);

call('about').then(({ version }) => { $('version').textContent = thisVersion = `Tinderust ${version}`; }).catch(() => {});
for (const b of document.querySelectorAll('[data-window]')) b.onclick = () => tell(b.dataset.window);
$('edges').append(...['n', 's', 'e', 'w', 'ne', 'nw', 'se', 'sw'].map((edge) => {
  const strip = el('div', { onpointerdown: (e) => { if (!e.button) tell(`resize:${edge}`); } });
  strip.dataset.edge = edge;
  return strip;
}));
let resizing;
addEventListener('resize', () => { menu.hidePopover(); cancelAnimationFrame(resizing); resizing = requestAnimationFrame(() => { if (!$('deck').hidden) drawBars(queued()); }); });
const scrollPage = (by) => topCard()?.querySelector('.reader')?.scrollBy({ top: by, behavior: calm.matches ? 'auto' : 'smooth' });
addEventListener('contextmenu', (e) => e.preventDefault());
addEventListener('keydown', (e) => {
  if (settings.open || $('warning').open) return; // nothing behind an open window reacts to keys
  if (e.ctrlKey && e.key === ',') { e.preventDefault(); openSettings(); return; }
  if (menu.matches(':popover-open')) return;
  if (e.altKey || e.metaKey || e.shiftKey) return;
  if (e.ctrlKey) { if (e.key.toLowerCase() === 'z' && !e.repeat) { e.preventDefault(); undo(); } return; }
  if ($('deck').hidden) return;
  if (e.key === 'ArrowUp' || e.key === 'ArrowDown') { e.preventDefault(); if (player) player.seekBy(e.key === 'ArrowUp' ? 5 : -5); else scrollPage(e.key === 'ArrowUp' ? -120 : 120); return; }
  if (e.key === 'PageUp' || e.key === 'PageDown') { e.preventDefault(); scrollPage((e.key === 'PageUp' ? -1 : 1) * ($('stack').querySelector('.card:not(.leaving) .reader')?.clientHeight ?? 0)); return; }
  if (e.repeat) return; // A held key repeats. Ignoring repeats keeps one press to one file.
  if (e.key === 'ArrowLeft') { e.preventDefault(); decide('delete'); }
  if (e.key === 'ArrowRight') { e.preventDefault(); decide('keep'); }
  if (e.key === ' ' && player && !e.target.closest?.('aside, .toolbar')) { e.preventDefault(); player.toggle(); }
  if (e.key.toLowerCase() === 'm') player?.mute();
});
// Space also "clicks" a focused button on release. Stop that while it controls playback.
addEventListener('keyup', (e) => { if (e.key === ' ' && player && !settings.open && !$('warning').open && !$('deck').hidden && !e.target.closest?.('aside, .toolbar')) e.preventDefault(); });

show('welcome');
showPractice();
call('places').then((found) => { places = found; drawColumn(); }).then(resume).catch((e) => toast(e.message));
