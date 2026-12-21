const zoom = document.querySelector('#zoom');
const preview = zoom.querySelector('img');
const choices = document.querySelectorAll('figcaption a');
for (const choice of choices) {
  choice.setAttribute('role', 'button');
  choice.addEventListener('keydown', event => {
    if (event.key === ' ') {
      event.preventDefault();
      choice.click();
    }
  });
  choice.addEventListener('click', event => {
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    for (const item of choices) item.setAttribute('aria-pressed', String(item === choice));
    preview.src = zoom.href = choice.href;
    preview.alt = 'Lux — ' + choice.textContent;
  });
}

const copy = document.querySelector('.shell button');
if (navigator.clipboard?.writeText) {
  const label = copy.textContent;
  const es = document.documentElement.lang === 'es';
  let reset;
  copy.hidden = false;
  copy.addEventListener('click', async () => {
    const code = document.querySelector('.shell code');
    try {
      await navigator.clipboard.writeText(code.textContent);
      copy.textContent = es ? 'Copiado' : 'Copied';
    } catch {
      window.getSelection().selectAllChildren(code);
      copy.textContent = es ? 'Copia manualmente' : 'Copy manually';
    }
    clearTimeout(reset);
    reset = setTimeout(() => { copy.textContent = label; }, 2500);
  });
}
