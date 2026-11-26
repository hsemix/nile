//! Compiles the prelude (about 400 KB of JavaScript that every script context runs before the page's own scripts) to
//! QuickJS bytecode at build time. Parsing that source took ~28 ms of every start; loading its bytecode takes ~2 ms.
//! The bytecode goes in `$OUT_DIR/prelude.qbc` and `lib.rs` embeds it. If anything here fails the file is left empty
//! and the engine evaluates the source instead, so the build never depends on this step.

use std::{env, fs, path::PathBuf};

include!("src/prelude_source.rs");

fn main() {
    for file in ["prelude.js", "edit.js", "web.js", "canvas.js", "audio.js", "crypto.js", "intl.js", "prelude_source.rs"] {
        println!("cargo:rerun-if-changed=src/{file}");
    }
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("prelude.qbc");
    let bytes = compile(&prelude()).unwrap_or_else(|| {
        println!("cargo:warning=could not precompile the script prelude; it will be parsed at startup");
        Vec::new()
    });
    fs::write(out, bytes).expect("write prelude.qbc");
}

/// The bytecode of `source` run as a global script, without its source text (function `toString()` and the source
/// lines in error messages come from the source; the line numbers in stack traces stay).
fn compile(source: &str) -> Option<Vec<u8>> {
    use rquickjs::{qjs, Context, Runtime};
    let runtime = Runtime::new().ok()?;
    let context = Context::full(&runtime).ok()?;
    context.with(|ctx| {
        let raw = ctx.as_raw().as_ptr();
        let name = std::ffi::CString::new("prelude.js").ok()?;
        // SAFETY: `raw` is this context; the compiled function and the buffer QuickJS allocates are released here.
        unsafe {
            let function = qjs::JS_Eval(raw, source.as_ptr().cast(), source.len() as _, name.as_ptr(), (qjs::JS_EVAL_TYPE_GLOBAL | qjs::JS_EVAL_FLAG_COMPILE_ONLY) as i32);
            if qjs::JS_VALUE_GET_TAG(function) == qjs::JS_TAG_EXCEPTION {
                return None;
            }
            let mut len: qjs::size_t = 0;
            let buf = qjs::JS_WriteObject(raw, &mut len, function, (qjs::JS_WRITE_OBJ_BYTECODE | qjs::JS_WRITE_OBJ_STRIP_SOURCE) as i32);
            qjs::JS_FreeValue(raw, function);
            if buf.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(buf, len as usize).to_vec();
            qjs::js_free(raw, buf.cast());
            Some(bytes)
        }
    })
}
