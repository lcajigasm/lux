# Temas y fuentes

Lux **1.10.0** incluye **20** temas de color y **8** fuentes de desarrollo
empaquetadas. La UI de temas y fuentes está verificada en macOS
([STATUS.md](../../STATUS.md)). Detalle: [THEMES.md](../../THEMES.md).

## Temas de color

Abre el selector **Color Theme** desde la paleta de comandos. Las flechas
previsualizan; Enter escribe `workbench.colorTheme`; Escape restaura el tema
anterior sin guardar.

Temas flagship integrados:

- **Lux Dark** (tema con nombre por defecto si no se sigue el sistema)
- **Lux Light**
- **Lux High Contrast**

Más 17 esquemas empaquetados: Monokai, Mariana, Breakers, Celeste, One Dark,
Dracula, Solarized Dark, Solarized Light, Nord, Gruvbox, Tokyo Night,
Catppuccin, Catppuccin Latte, GitHub Dark, GitHub Light, Ayu, Rosé Pine.

### Apariencia del sistema

Pon `"workbench.colorTheme": "system"` para seguir Dark / Light de macOS
(mapea a Lux Dark / Lux Light). Un tema con nombre desde el selector deja de
seguir el SO.

### Clave de ajustes

```jsonc
{
  "workbench.colorTheme": "system" // o "lux-dark", "Monokai", …
}
```

Coloca un `.sublime-color-scheme` en el directorio de usuario `themes/` para
añadir o sobrescribir un nombre. Ver [THEMES.md](../../THEMES.md).

## Fuentes

Ocho familias monoespaciadas SIL OFL 1.1 viajan en la app (sin instalación
aparte):

| Familia | Notas |
|---|---|
| JetBrains Mono | ligaduras `calt` |
| Fira Code | ligaduras `calt` |
| Geist Mono | neo-grotesca suiza |
| Monaspace Neon | texture healing `calt` |
| IBM Plex Mono | |
| Source Code Pro | |
| Cascadia Code | ligaduras `calt` |
| Intel One Mono | legibilidad / baja visión |

`system` usa el valor por defecto de la plataforma (`SF Mono` / `Menlo` en
macOS) y solo carga la familia activa, fuera del hilo de UI. Elige fuentes en
Ajustes (`Cmd+,`) con previsualización de ligaduras en vivo.

### Clave de ajustes

```jsonc
{
  "editor.fontFamily": "JetBrains Mono" // o "system", "Fira Code", …
}
```

## Relacionado

- [Ajustes](settings.md)
- [STATUS.md](../../STATUS.md)
- [https://lcajigasm.github.io/lux/es/](https://lcajigasm.github.io/lux/es/)
