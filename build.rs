// Compile the embedded JS once so one-shot CLI calls skip parsing the whole bundle.
use rquickjs::{CatchResultExt, Context, Module, Runtime, module::*};
use std::{env, fs, path::PathBuf};

fn main() {
    // The web worker runs the same JavaScript directly in the browser.
    if env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "wasm32" {
        return;
    }
    let mut source = String::new();
    for path in ["assets/mermaid/mermaid.min.js", "js/render.js"] {
        println!("cargo:rerun-if-changed={path}");
        source.push_str(&fs::read_to_string(path).unwrap());
        source.push('\n');
    }
    let rt = Runtime::new().unwrap();
    rt.set_max_stack_size(4 * 1024 * 1024);
    let ctx = Context::full(&rt).unwrap();
    let bytes = ctx.with(|ctx| {
        let module = Module::declare(ctx.clone(), "mermaid.js", source)
            .catch(&ctx)
            .expect("compile the Mermaid bundle");
        module
            .write(WriteOptions {
                endianness: match env::var("CARGO_CFG_TARGET_ENDIAN").unwrap().as_str() {
                    "big" => WriteOptionsEndianness::Big,
                    _ => WriteOptionsEndianness::Little,
                },
                strip_source: true,
                strip_debug: true,
                ..Default::default()
            })
            .unwrap()
    });
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("mermaid.bin"),
        bytes,
    )
    .unwrap();
}
