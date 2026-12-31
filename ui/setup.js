'use strict';
// The small window that installs or removes the app.
const $ = (id) => document.getElementById(id);
const tell = (message) => window.ipc?.postMessage(message);
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
async function call(name, body = {}) {
  const response = await fetch(`/api/${name}`, { method: 'POST', body: JSON.stringify(body) });
  const data = await response.json();
  if (!response.ok) throw new Error(translateMessage(data.error));
  return data;
}
translatePage();
const removing = location.hash === '#remove';
function draw(title, text, choice, button, on) {
  $('title').textContent = title;
  $('text').textContent = t(text);
  $('choice').textContent = t(choice);
  $('go').textContent = t(button);
  $('option').checked = on;
}
if (removing) draw(t('Remove Tinderust?'), 'Your files stay where they are, and so does your Recycle Bin.', 'Also remove my settings', 'Remove', false);
else call('about').then(({ version, installed }) => draw(
  t(installed ? 'Update to Tinderust {version}' : 'Install Tinderust {version}', { version }),
  installed ? 'Your folders and settings are kept.' : 'Only for you, so Windows does not ask for a password.',
  'Desktop shortcut', installed ? 'Update' : 'Install', !installed));

$('go').onclick = async () => {
  $('go').disabled = $('option').disabled = true;
  const button = $('go').textContent;
  $('go').textContent = t(removing ? 'Removing' : 'Installing');
  try {
    await call(removing ? 'remove' : 'install', removing ? { settings: $('option').checked } : { desktop: $('option').checked });
    if (removing) { $('title').textContent = t('Tinderust was removed'); $('text').textContent = t('You can close this window.'); document.body.classList.add('finished'); await wait(2500); }
    else await wait(900); // the app's own window opens on top of this one
    tell('close');
  } catch (e) {
    $('text').textContent = e.message;
    $('go').textContent = button;
    $('go').disabled = $('option').disabled = false;
  }
};
$('close').onclick = () => tell('close');
addEventListener('keydown', (e) => { if (e.key === 'Escape') tell('close'); });
addEventListener('contextmenu', (e) => e.preventDefault());
