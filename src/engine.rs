use anyhow::{Result, anyhow};
use rquickjs::{CatchResultExt, CaughtError, Context, Function, Module, Object, Promise, Runtime};
use std::time::{Duration, Instant};

const BYTECODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/mermaid.bin"));

pub struct Engine {
    context: Context,
    runtime: Runtime,
}

fn js_error(err: CaughtError<'_>) -> anyhow::Error {
    match err {
        CaughtError::Exception(ex) => anyhow!("{}", ex.message().unwrap_or_else(|| ex.to_string())),
        other => anyhow!("{other}"),
    }
}

impl Engine {
    pub fn new() -> Result<Self> {
        let runtime = Runtime::new()?;
        runtime.set_memory_limit(128 * 1024 * 1024);
        runtime.set_max_stack_size(1024 * 1024);
        let context = Context::full(&runtime)?;
        context.with(|ctx| {
            // SAFETY: build.rs compiled these immutable bytes with the same
            // QuickJS version and target endianness. They live for the entire
            // process. Diagram text is only ever a string argument below.
            unsafe { Module::load(ctx.clone(), BYTECODE) }
                .and_then(Module::eval)
                .and_then(|(_, ready)| ready.finish::<()>())
                .catch(&ctx)
                .map_err(js_error)
        })?;
        Ok(Self { context, runtime })
    }

    pub fn layout(&self, source: &str, theme: &str) -> Result<(String, String)> {
        let deadline = Instant::now() + Duration::from_secs(10);
        self.runtime
            .set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
        let result = self.context.with(|ctx| {
            let call = || -> rquickjs::Result<_> {
                let render: Function = ctx.globals().get("renderDiagram")?;
                let promise: Promise = render.call((source, theme))?;
                let diagram: Object = promise.finish()?;
                Ok((diagram.get("svg")?, diagram.get("theme")?))
            };
            call().catch(&ctx).map_err(js_error)
        });
        self.runtime.set_interrupt_handler(None);
        result
    }
}
