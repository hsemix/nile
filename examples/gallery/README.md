# Nile Gallery

A desktop control gallery inspired by the browse / live sample / source workflow
of WinUI Gallery. This app uses Nile controls and CSS; it does not embed WinUI.
No build step, package manager, or network resources are needed for the gallery.

Run from the repository root:

```sh
cargo run -p nile-shell -- examples/gallery/index.html
```

The gallery includes:

- Home, All controls, category navigation, and Favorites.
- Search by name, category, or description, with an empty-result state.
- Sixteen live examples covering buttons, checkbox, radio group, slider, text,
  password, select, tabs, accordion, calendar, dialog, notification, progress,
  utility CSS, semantic system colors, and a virtualized DataGrid.
- Source panels showing the exact HTML used for each live sample, with JavaScript
  usage notes where a control needs it.
- Native window caption roles, keyboard focus, system light/dark colors, and a
  Windows presentation theme. Ctrl/Cmd+K focuses search; Escape clears it.
- Favorites saved locally when localStorage is available. Control inputs are
  transient samples; they reset when you navigate away.

Some names follow familiar gallery conventions: ComboBox demonstrates HTML
`select`, TabView demonstrates `nile-tabs`, and Expander demonstrates
`nile-accordion`. They are Nile implementations, not WinUI API equivalents.
The theme selection sample only demonstrates a select; it does not change the
application's theme. Dialog and notification actions affect preview data only.

The DataGrid sample contains 1,000 inventory records with sortable and resizable
columns, multi-selection, product/category filtering, an editable Stock column,
and a reset action. Its source panel includes the setup JavaScript as well as the
markup. Edits stay in the sample only.

## Adding a sample

Add an entry to `controls` in `gallery.js` with a unique `id`, display `name`,
`group`, `icon`, `description`, and literal HTML `markup`. Categories are derived
from the entries. The source panel escapes that same markup for display.

For a simple event, set `target`, `event`, and `read(element, event)`. For a button,
use the `events` map (element ID to feedback message). More involved examples can
attach handlers in `wire()`. Register custom controls through `@nile/ui`.

`gallery.css` provides the application shell and Windows-style presentation.
`themes/utilities/nile.css` supplies static utility classes used by the app and
its utility CSS example. There is no generated styling pipeline.

## Verification

```sh
cargo test -p nile-engine --lib gallery_navigation_search_and_live_samples
cargo run -p nile-shell -- examples/gallery/index.html --png /tmp/gallery.png --width 1180 --height 820
```

Headless rendering verifies layout and in-page interactions. Moving the window,
caption buttons, Windows Snap Layouts, Mica, and native keyboard focus require a
GUI run on the target platform.
