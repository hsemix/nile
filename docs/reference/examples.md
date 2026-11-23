# Runnable example catalog

[Reference index](README.md)

Run any HTML entry from the repository root:

```sh
cargo run -p nile-shell -- examples/pos/index.html
```

For a headless check, append `--png /tmp/example.png --width 1280 --height 820`.
Inspect terminal errors as well as the picture. Native menus/dialogs and window
ownership require a GUI run; PNG success does not verify them.

## Application examples

| Entry | Features/workflows | Persistence and limitations |
|---|---|---|
| [Retail counter](../../examples/retail-counter/index.html) | Aronium-style dark checkout reference, receipt, search, keyboard shortcuts, held sales, discounts and demo payments | In-memory sample data; no payment or hardware integration. [Instructions](../../examples/retail-counter/README.md) |
| [Neon Breaker](../../examples/neon-breaker/index.html) | Three-sector arcade game, fixed-step physics, Canvas rendering, keyboard/mouse controls, power-ups, pooled audio and music | Local high score/settings; CPU rendering. [Run, package and verify](../../examples/neon-breaker/README.md) |
| [System theme](../../examples/system-theme/index.html) | Optional OS appearance, control states and components | External CSS package; [loading guide](../../themes/system/README.md) |
| [POS](../../examples/pos/index.html) | Product search/categories, quantities, discount, customers, held carts, cash/change, simulated card/mobile, receipts and reports | In-memory sample data; no real payments, database, authentication or printing. [Instructions](../../examples/pos/README.md) |
| [File explorer](../../examples/file-explorer/index.html) | Real directory tree, filtering, sorting, text preview, history, context menu and split panes | Read-only application; synchronous filesystem access, text previews ≤64 KB. [Instructions](../../examples/file-explorer/README.md) |
| [Northstar Workspace](../../examples/workspace/index.html) | Desktop workbench with menus/toolbars, project tree, tabbed documents, editable properties, resizable panes, activity, persistent projects/tasks, rich notes, backups and PDF reports | Local single-user app; SQLite extension build required. [Run, package and verify](../../examples/workspace/README.md) |
| [Explorer-style tabs](../../examples/tabs/index.html) | Add/close/switch tabs, per-tab folder history and search, keyboard navigation and custom window chrome | In-memory sample folders; no tab reordering or detaching. [Instructions](../../examples/tabs/README.md) |
| [Virtual grid](../../examples/virtual-grid/index.html) | Up to 1M×100 logical cells, two-axis virtualization, jumps, keyboard navigation and sparse edits | Generated data; in-memory edits, fixed tracks. [Implementation](../../examples/virtual-grid/README.md) |
| [Spreadsheet](../../examples/excel/index.html) | Two sheets, formulas, cell editing/formatting, navigation and undo | Local saving; small fixed grid and documented formula subset. [Instructions](../../examples/excel/README.md) |
| [Word ribbon](../../examples/word-ribbon.html) | Live rich text, format/alignment/lists, search, clipboard, tables/images and print-layout view | Save/share/print buttons remain demos; page breaks use engine pagination. [Editing guide](../guide/rich-text-editing.md) |
| [Menubar](../../examples/menubar.html) | Nested custom menus, keyboard commands, editor, selection preservation and context menu | Draft in localStorage; not a native OS menu. [Script](../../examples/menubar.js) |
| [Gallery](../../examples/gallery/index.html) | Searchable desktop control catalog, live examples, source panels, categories and saved favorites | Sixteen Nile samples; [instructions](../../examples/gallery/README.md) |
| [Workbench](../../examples/workbench/index.html) | Nine interfaces: settings, dashboard, kanban, mail, IDE, inventory, calendar, media, slides | In-memory sample flows; no real email/media/code execution. [Instructions](../../examples/workbench/README.md) |
| [Todo](../../examples/todo/index.html) | Modules, JSX, state and reconciliation | Small component example |
| [Components in JSX](../../examples/jsx-components.html) | New tags and inputs from classes and JSX: `customElements.define`, `content()`, `"on click at span"`, class components as JSX tags | A rating input, a quantity stepper and a badge |
| [First app](../../examples/getting-started/index.html) | Inputs, events, selection, theme and basic layout | Tutorial entry |
| [Bootstrap](../../examples/bootstrap/run.js) | Hidden startup script opens application window | Native shell run required |
| [C host](../../examples/c/render.c) | Embedding, script/host bridge, input and rendering | Build instructions in [embedding](../guide/embedding.md) |

## Engine feature pages

Each page is a focused runnable example rather than a promise of complete
browser compatibility.

| Page | Demonstrates |
|---|---|
| [anim-events.html](../../examples/anim-events.html) | Transition/animation lifecycle events |
| [animations.html](../../examples/animations.html) | Transitions, keyframes and timing |
| [audit.html](../../examples/audit.html) | DOM/layout feature audit |
| [components.html](../../examples/components.html) | Class components and lifecycle |
| [controls2.html](../../examples/controls2.html) | Additional engine-drawn controls |
| [css-compat.html](../../examples/css-compat.html) | CSS compatibility checks |
| [dialogs.html](../../examples/dialogs.html) | Native and inline message/file dialogs, question boxes with Cancel or as a task dialog |
| [editor.html](../../examples/editor.html) | Contenteditable, formatting, selection and history |
| [fetch.html](../../examples/fetch.html) | File requests, networking and storage |
| [fixed.html](../../examples/fixed.html) | Fixed/sticky positioning and scroll hit testing |
| [float.html](../../examples/float.html) | Floats, clear and wrapped text |
| [font-face.html](../../examples/font-face.html) | Local TTF/WOFF2 custom fonts |
| [forms.html](../../examples/forms.html) | Text controls, checkbox/radio, input events and selection |
| [customer-form.html](../../examples/customer-form.html) | A desktop data-entry form: native menu bar, toolbar, grouped fields, rich-text notes, status bar, system theme with light and dark colours |
| [utilities.html](../../examples/utilities.html) | Static utility CSS: layout, spacing, semantic colors, state variants, and an interactive form; [class reference](../../themes/utilities/README.md) |
| [dark-titlebar.html](../../examples/dark-titlebar.html) | `color-scheme: dark` on a normal framed window: the native title bar and frame go dark too, whatever the system theme |
| [settings-chrome.html](../../examples/settings-chrome.html) | A Windows 11 Settings-style window: no system frame, the page draws the title bar (back button, search box, caption buttons with the window roles), Mica material, light and dark |
| [frames-transformed.html](../../examples/frames-transformed.html) | Clipped/transformed frames |
| [frames.html](../../examples/frames.html) | Nested documents and frame messages |
| [frameset.html](../../examples/frameset.html) | Resizable native pane splitters |
| [gradients.html](../../examples/gradients.html) | Linear/radial/repeating gradients |
| [grid.html](../../examples/grid.html) | Grid tracks, alignment and placement |
| [hello.html](../../examples/hello.html) | Basic HTML/CSS rendering |
| [image-editing.html](../../examples/image-editing.html) | Image resize and editable table commands |
| [images.html](../../examples/images.html) | Local raster images and backgrounds |
| [ime.html](../../examples/ime.html) | Input-method composition |
| [include.html](../../examples/include.html) | Markup includes and media fallback |
| [inline.html](../../examples/inline.html) | Inline text layout and decorations |
| [inputs.html](../../examples/inputs.html) | Range, number, color, date/time and files |
| [inset-shadow.html](../../examples/inset-shadow.html) | Outer/inset box shadows |
| [interact.html](../../examples/interact.html) | Hover, active, focus and pointer interaction |
| [listbox.html](../../examples/listbox.html) | Multiple select/list scrolling |
| [live-regions.html](../../examples/live-regions.html) | Accessibility live announcements |
| [markers.html](../../examples/markers.html) | List markers, numbering and generated marker content |
| [measure.html](../../examples/measure.html) | Geometry and computed styles |
| [menubar.html](../../examples/menubar.html) | Custom popup-based menubar |
| [native-menu.html](../../examples/native-menu.html) | OS menu bar markup and accelerators |
| [nile-modules.html](../../examples/nile-modules.html) | Built-in module helpers |
| [number.html](../../examples/number.html) | Number stepping and input limits |
| [optgroup.html](../../examples/optgroup.html) | Grouped select options and disabled headings |
| [pagination.html](../../examples/pagination.html) | Page breaks, tables and PDF |
| [popups.html](../../examples/popups.html) | Popup positioning, context menus and detached portals |
| [capslock-warning.html](../../examples/capslock-warning.html) | A Caps Lock balloon under a password field (`Event.keyState("CapsLock")`, a popup in an OS window of its own) |
| [window-flags.html](../../examples/window-flags.html) | `window-topmost` and `window-mouse-passthrough` on the window and on a popup, toggled live |
| [position.html](../../examples/position.html) | Relative/absolute positioning |
| [print-layout.html](../../examples/print-layout.html) | Paged on-screen editable document |
| [pseudo.html](../../examples/pseudo.html) | Generated before/after content |
| [radius.html](../../examples/radius.html) | Corner radii and percentages |
| [scripting.html](../../examples/scripting.html) | DOM events and timers |
| [scrolling.html](../../examples/scrolling.html) | Overflow, wheel input and JS scroll |
| [selectors.html](../../examples/selectors.html) | Selector matching and state flags |
| [shape-outside.html](../../examples/shape-outside.html) | Geometric float outlines |
| [stacking.html](../../examples/stacking.html) | Z-index, opacity and stacking contexts |
| [static-position.html](../../examples/static-position.html) | Absolute elements with automatic offsets |
| [stress.html](../../examples/stress.html) | Large DOM performance workload |
| [subsup.html](../../examples/subsup.html) | Inline vertical alignment |
| [table-fixed.html](../../examples/table-fixed.html) | Explicit table column widths |
| [tables.html](../../examples/tables.html) | Semantic tables, spans and spacing |
| [transforms.html](../../examples/transforms.html) | 2D transforms |
| [transforms3d.html](../../examples/transforms3d.html) | Projected 3D transforms |
| [window.html](../../examples/window.html) | Window attributes and frameless chrome |
| [drawer.html](../../examples/drawer.html) | `@nile/ui` drawer from any edge, backdrop and no-script triggers |
| [splitter.html](../../examples/splitter.html) | `@nile/ui` splitter: drag, keyboard, collapse, remembered sizes |
| [data-grid.html](../../examples/data-grid.html) | `@nile/ui` data grid: 100,000 virtual rows, sorting, selection, resize |
| [barcodes.html](../../examples/barcodes.html) | `@nile/ui` Code 128/39, EAN-13/8, UPC-A and QR |
| [ui-dialogs.html](../../examples/ui-dialogs.html) | `@nile/ui` confirm/prompt/dialog, toasts and keyboard shortcuts |
| [ui-navigation.html](../../examples/ui-navigation.html) | `@nile/ui` tabs, accordion and a tile grid with shortcut keys |
| [ui-combobox.html](../../examples/ui-combobox.html) | `@nile/ui` combobox: markup options, script items with groups and hints, async source |
| [ui-ribbon.html](../../examples/ui-ribbon.html) | `@nile/ui` Microsoft-style ribbon: tabs, groups, drop-downs, toggles, contextual tab, collapse |
| [ui-charts.html](../../examples/ui-charts.html) | `@nile/ui` bar, line, stacked area and donut charts with tooltips |
| [ui-tree.html](../../examples/ui-tree.html) | `@nile/ui` tree: lazy children, filter, icons, keyboard |
| [ui-inputs.html](../../examples/ui-inputs.html) | `@nile/ui` number keypad (field and PIN), calendar, date field and date range with presets |
| [ui-commands.html](../../examples/ui-commands.html) | `@nile/ui` popup menu with submenus, context menu, command palette and a customer picker |
| [ui-wizard.html](../../examples/ui-wizard.html) | `@nile/ui` wizard with validation, an async step check, optional and skipped steps |
| [printing.html](../../examples/printing.html) | `Window.this.print()`, `exportPdf`, `@nile/print` printer list and an ESC/POS receipt with a text preview, sent to an installed or network printer |
| [media/](../../examples/media/index.html) | `@media` extension: camera preview and photo, microphone level and WAV recording (build the extension first) |
| [calculator/](../../examples/calculator/index.html) | The Sciter SDK calculator, unchanged: one page for browsers (`display: grid`) and Sciter (`flow: grid(...)`, `size: *`, an `<include media="sciter">` window caption with `window-*` constants) |
| [serial.html](../../examples/serial.html) | `@nile/serial` terminal: list ports, open, send, receive, toggle DTR |
| [mail.html](../../examples/mail.html) | `@nile/mail` form: SMTP settings, message source preview, password kept in `@nile/keychain` |
| [sciter-flow.html](../../examples/sciter-flow.html) | Sciter layout CSS: `flow:`, `*` units, `size:`, `dip`, `flow: grid(...)`, tag shortcuts |
| [sciter-align.html](../../examples/sciter-align.html) | Sciter `horizontal-align` / `content-horizontal-align` and `content-vertical-align` (`vertical-align` on a block): where a box's content sits inside it, e.g. right-aligned form labels |
| [sciter-paths.html](../../examples/sciter-paths.html) | Sciter `url(path:...)` images, `foreground-image`, `var(name)`, window constants |
| [windows.html](../../examples/windows.html) | Multiple windows, modal result and shared messages |
| [word-ribbon.html](../../examples/word-ribbon.html) | Word-style editing ribbon |

[External CSS example](../../examples/css-file/index.html) demonstrates stylesheet links and imports.
Nested frame/include/window files support their parent demos and are not separate application entry points.
