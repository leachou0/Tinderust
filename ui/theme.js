'use strict';
// Runs before the page is drawn, so the window never flashes the wrong theme.
const ACCENTS = { pink: ['Tinderust', '#d688bd'], violet: ['Violet', '#8b7cf6'], blue: ['Blue', '#5b9df5'], cyan: ['Cyan', '#3fc1d9'], amber: ['Amber', '#e5a93d'], graphite: ['Graphite', '#b9bcc6'] };
const look = { mode: 'dark', accent: 'pink', custom: '#7bc47f' };
try {
  const saved = JSON.parse(localStorage.getItem('look')) || {};
  if (['light', 'dark', 'system'].includes(saved.mode)) look.mode = saved.mode;
  if (saved.accent === 'custom' || Object.hasOwn(ACCENTS, saved.accent)) look.accent = saved.accent;
  if (/^#[0-9a-f]{6}$/i.test(saved.custom)) look.custom = saved.custom;
} catch {}
const systemDark = matchMedia('(prefers-color-scheme: dark)');
function applyLook() {
  const root = document.documentElement;
  root.dataset.theme = look.mode === 'system' ? (systemDark.matches ? 'dark' : 'light') : look.mode;
  root.dataset.accent = look.accent;
  root.style.setProperty('--pick', look.accent === 'custom' ? look.custom : ACCENTS[look.accent][1]);
  // The window's own edge takes the same color, so no line shows around the page.
  window.ipc?.postMessage(`frame:${getComputedStyle(root).getPropertyValue('--shell').trim()}`);
}
applyLook();
