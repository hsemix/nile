// The JavaScript the engine runs in every context before the page's own scripts. Included by `lib.rs` and by `build.rs`
// (which compiles the result to bytecode), so the two always see the same text.

const EDIT: &str = include_str!("edit.js");
const WEB: &str = include_str!("web.js");
const CANVAS: &str = include_str!("canvas.js");
const AUDIO: &str = include_str!("audio.js");
const CRYPTO: &str = include_str!("crypto.js");
const INTL: &str = include_str!("intl.js");

/// `prelude.js` with the pieces spliced in at their `/*@NAME@*/` markers.
fn prelude() -> String {
    include_str!("prelude.js").replace("/*@EDIT@*/", EDIT).replace("/*@WEB@*/", &WEB.replace("/*@CANVAS@*/", CANVAS).replace("/*@AUDIO@*/", AUDIO).replace("/*@CRYPTO@*/", CRYPTO).replace("/*@INTL@*/", INTL))
}
