let wasm;

async function initWasm() {
  try {
    const mod = await import('./pkg/ar_transliteration.js');
    await mod.default();
    wasm = mod;
    document.getElementById('arabic-input').addEventListener('input', update);
    document.getElementById('strict-toggle').addEventListener('change', onStrictToggle);
    document.getElementById('tanwin-toggle').addEventListener('change', update);
    document.getElementById('assimilate-toggle').addEventListener('change', update);
    document.getElementById('font-select').addEventListener('change', onFontChange);

    document.querySelectorAll('.example-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        document.getElementById('arabic-input').value = btn.dataset.text;
        update();
      });
    });

    update();
  } catch (e) {
    document.getElementById('latin-output').textContent = 'Failed to load WASM module.';
    console.error(e);
  }
}

function onFontChange() {
  const font = document.getElementById('font-select').value;
  document.getElementById('transliterator').style.setProperty('--arabic-font', `'${font}'`);
}

function onStrictToggle() {
  const strict = document.getElementById('strict-toggle').checked;
  document.getElementById('advanced-options').style.display = strict ? 'none' : 'block';
  if (strict) {
    document.getElementById('tanwin-toggle').checked = false;
    document.getElementById('assimilate-toggle').checked = false;
  }
  update();
}

function update() {
  if (!wasm) return;
  const input = document.getElementById('arabic-input').value;
  const tanwin = document.getElementById('tanwin-toggle').checked;
  const assimilate = document.getElementById('assimilate-toggle').checked;
  const output = wasm.arabic_to_latin(input, tanwin, assimilate);
  document.getElementById('latin-output').textContent = output;
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', initWasm);
} else {
  initWasm();
}
