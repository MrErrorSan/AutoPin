// The demo.
const desk = document.querySelector('.desk');
const buttons = [...document.querySelectorAll('[data-go]')];
const toggle = document.querySelector('.switch');
const status = document.querySelector('.status');
let timers = [];

function show(desktop, on) {
  desk.dataset.desktop = desktop;
  desk.dataset.autopin = on ? 'on' : 'off';
  buttons.forEach(b => b.setAttribute('aria-pressed', b.dataset.go === desktop));
  toggle.setAttribute('aria-checked', on);
  status.textContent = on ? 'Chat and music stay on the second monitor.'
    : desktop === '1' ? 'AutoPin is off. Now switch to another desktop.'
    : 'Chat and music are gone: Windows switched both monitors.';
}

function byHand(desktop, on) {
  timers.forEach(clearTimeout);
  status.setAttribute('aria-live', 'polite');
  show(desktop, on);
}

buttons.forEach(b => b.addEventListener('click', () => byHand(b.dataset.go, desk.dataset.autopin === 'on')));
toggle.addEventListener('click', () => byHand(desk.dataset.desktop, desk.dataset.autopin !== 'on'));

// It switches three times by itself, then waits for the visitor.
if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
  timers = ['2', '3', '1'].map((d, i) => setTimeout(show, 1200 + i * 1400, d, true));
}

const copy = document.getElementById('copy');
copy.addEventListener('click', async () => {
  const code = document.getElementById('cmd');
  try {
    await navigator.clipboard.writeText(code.textContent);
    copy.textContent = 'Copied';
  } catch {
    getSelection().selectAllChildren(code);
    copy.textContent = 'Press Ctrl+C';
  }
  setTimeout(() => { copy.textContent = 'Copy'; }, 2000);
});

// Points the download links straight at the latest setup. Without an answer they open the release page.
fetch('https://api.github.com/repos/MrErrorSan/AutoPin/releases/latest')
  .then(r => r.ok ? r.json() : Promise.reject())
  .then(release => {
    const setup = release.assets.find(a => a.name.endsWith('.exe'));
    if (!setup) return;
    document.querySelectorAll('[data-download]').forEach(a => { a.href = setup.browser_download_url; });
    document.querySelector('[data-version]').textContent = `Version ${release.tag_name.replace(/^v/, '')}, ${(setup.size / 1e6).toFixed(0)} MB.`;
  })
  .catch(() => {});
