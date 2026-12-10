// Lux Landing Page Interactivity

document.addEventListener('DOMContentLoaded', () => {
  const lang = (document.documentElement.lang || 'en').toLowerCase().startsWith('es')
    ? 'es'
    : 'en';

  const shortcutNames = {
    en: [
      "Goto Anything",
      "Command Palette",
      "Settings",
      "Add Next Occurrence",
      "Skip Occurrence",
      "Select All Occurrences",
      "Split Selection into Lines",
      "Column Selection",
      "Layout 1 / 2 / 3 / 4 / Grid",
      "Focus Pane Group",
      "Fold / Unfold Code",
      "Toggle Terminal PTY"
    ],
    es: [
      "Ir a cualquier cosa",
      "Paleta de comandos",
      "Ajustes",
      "Añadir siguiente ocurrencia",
      "Omitir ocurrencia",
      "Seleccionar todas las ocurrencias",
      "Dividir selección en líneas",
      "Selección en columna",
      "Diseño 1 / 2 / 3 / 4 / Cuadrícula",
      "Enfocar grupo de paneles",
      "Plegar / Desplegar código",
      "Mostrar/ocultar terminal PTY"
    ]
  };

  const shortcutKeys = [
    { mac: ["Cmd", "P"], win: ["Ctrl", "P"] },
    { mac: ["Cmd", "Shift", "P"], win: ["Ctrl", "Shift", "P"] },
    { mac: ["Cmd", ","], win: ["Ctrl", ","] },
    { mac: ["Cmd", "D"], win: ["Ctrl", "D"] },
    { mac: ["Cmd", "K", "Cmd", "D"], win: ["Ctrl", "K", "Ctrl", "D"] },
    { mac: ["Ctrl", "Cmd", "G"], win: ["Alt", "F3"] },
    { mac: ["Cmd", "Shift", "L"], win: ["Ctrl", "Shift", "L"] },
    { mac: ["Option", "Drag"], win: ["Alt", "Drag"] },
    { mac: ["Cmd", "Option", "1..5"], win: ["Alt", "Shift", "1..5"] },
    { mac: ["Ctrl", "1..4"], win: ["Ctrl", "1..4"] },
    { mac: ["Cmd", "Option", "[ / ]"], win: ["Ctrl", "Shift", "[ / ]"] },
    { mac: ["Cmd", "`"], win: ["Ctrl", "`"] }
  ];

  const shortcutData = shortcutKeys.map((keys, i) => ({
    name: shortcutNames[lang][i],
    mac: keys.mac,
    win: keys.win
  }));

  const copyLabels = {
    en: { idle: "Copy", done: "Copied!" },
    es: { idle: "Copiar", done: "¡Copiado!" }
  };

  const shortcutsGrid = document.getElementById('shortcuts-grid');
  const shortcutTabs = document.querySelectorAll('.shortcut-tab');
  let currentOS = 'mac';

  function renderShortcuts(os) {
    if (!shortcutsGrid) return;
    shortcutsGrid.innerHTML = '';
    shortcutData.forEach(item => {
      const card = document.createElement('div');
      card.className = 'shortcut-card';

      const name = document.createElement('span');
      name.className = 'shortcut-name';
      name.textContent = item.name;

      const keys = document.createElement('div');
      keys.className = 'shortcut-keys';

      const keyList = os === 'mac' ? item.mac : item.win;
      keyList.forEach(k => {
        const kbd = document.createElement('kbd');
        kbd.textContent = k;
        keys.appendChild(kbd);
      });

      card.appendChild(name);
      card.appendChild(keys);
      shortcutsGrid.appendChild(card);
    });
  }

  shortcutTabs.forEach(tab => {
    tab.addEventListener('click', () => {
      shortcutTabs.forEach(t => t.classList.remove('active'));
      tab.classList.add('active');
      currentOS = tab.getAttribute('data-os');
      renderShortcuts(currentOS);
    });
  });

  renderShortcuts(currentOS);

  // Copy Build Command
  const copyBtn = document.getElementById('copy-btn');
  const copyText = document.getElementById('copy-text');
  if (copyBtn) {
    copyBtn.addEventListener('click', () => {
      const cmd = "git clone https://github.com/lcajigasm/lux.git\ncd lux && cargo build --release";
      navigator.clipboard.writeText(cmd).then(() => {
        copyText.textContent = copyLabels[lang].done;
        copyBtn.style.background = "rgba(232, 175, 72, 0.2)";
        setTimeout(() => {
          copyText.textContent = copyLabels[lang].idle;
          copyBtn.style.background = "";
        }, 2000);
      });
    });
  }
});
