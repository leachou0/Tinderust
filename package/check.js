// Runs inside a test build (TINDERUST_SCRIPT) and reports what works in this system's web view.
(async () => {
  const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
  const results = {}, start = Date.now();
  const test = async (name, job) => {
    try { results[name] = await Promise.race([job(), sleep(12000).then(() => 'TIMEOUT')]); } catch (e) { results[name] = `FAILED ${e}`; }
  };
  while (!(document.readyState === 'complete' && typeof loadPlaces !== 'undefined')) await sleep(50);
  await sleep(800);
  const post = (name, body = {}) => fetch(`/api/${name}`, { method: 'POST', body: JSON.stringify(body) }).then((r) => r.json());
  await test('system', async () => [SYSTEM, location.href, navigator.userAgent, `${innerWidth}x${innerHeight}`]);
  await test('about', () => post('about'));
  await test('places', async () => (await post('places', {})).map((p) => `${p.label} ${p.path} ${p.count}`));
  await test('body reaches the program', async () => (await post('open', { path: '/' })).error);
  await test('names', async () => [$('empty-bin').textContent, document.querySelector('.tally h2').textContent, $('open-settings').title, translateMessage('Windows or your apps need /x/Windows. Nothing in it can be deleted here.')]);
  await test('demo', async () => { await go(null, 'demo'); await sleep(1200); return [session.queue.length, $('stack').children.length]; });
  const file = (name) => session.files.find((f) => f.name === name);
  await test('pdf page', async () => { const r = await fetch(url('page', file('invoice 0042.pdf'), { px: 320 })); const b = await createImageBitmap(await r.blob()); return [r.status, b.width, b.height]; });
  for (const name of ['beach at noon.jpg', 'lake ride.mp4', 'printer-driver-setup.zip']) await test(`thumbnail ${name}`, async () => {
    const r = await fetch(url('thumb', file(name), { px: 256, icon: 0 })); const b = await createImageBitmap(await r.blob()); return [r.status, b.width, b.height];
  });
  for (const [tag, name] of [['video', 'lake ride.mp4'], ['audio', 'voice memo 12.wav']]) await test(`plays ${tag}`, async () => {
    const media = Object.assign(document.createElement(tag), { src: (window.STREAM || '') + url('raw', file(name)), muted: true });
    document.body.append(media);
    const failed = new Promise((done) => { media.onerror = () => done(`error ${media.error?.code} ${media.error?.message}`); });
    const played = media.play().then(async () => { await sleep(1200); return [media.currentTime > 0.3, media.duration, media.videoWidth]; });
    try { return await Promise.race([failed, played]); } finally { media.remove(); }
  });
  await test('delete and undo', async () => {
    const before = session.queue.length, name = current().name;
    decide('delete'); await sleep(1500);
    const middle = session.queue.length;
    await undo(); await sleep(1200);
    return [before, middle, session.queue.length, current().name === name, $('toast').textContent];
  });
  await test('player in the card', async () => {
    const clip = file('lake ride.mp4');
    session.queue.sort((a, b) => (b === clip) - (a === clip)); render(); await sleep(2500);
    const media = document.querySelector('#stack video');
    return [media?.currentTime > 0.2, media?.error?.message ?? null, document.querySelector('.player .time')?.textContent];
  });
  await test('bin', () => post('bin'));
  await test('update check', () => post('update_check'));
  await test('keys', async () => {
    dispatchEvent(new KeyboardEvent('keydown', { key: ',', metaKey: SYSTEM === 'mac', ctrlKey: SYSTEM !== 'mac' }));
    await sleep(300); const open = settings.open; settings.close(); return open;
  });
  await test('languages', async () => { const out = {}; for (const l of ['tr', 'fr', 'es', 'en']) { setLanguage(l); out[l] = [$('empty-bin').textContent, document.querySelector('.tally h2').textContent, $('modes').lastElementChild.textContent, translateMessage('Windows did not delete it.')]; } return out; });
  results.seconds = (Date.now() - start) / 1000;
  tell(`report:${JSON.stringify(results, null, 1)}`);
})();
