//! Disable-console-output transform — port of upstream's `ConsoleOutputDisableExpression*`
//! helpers.
//!
//! Upstream source: `custom-code-helpers/console-output/templates/`
//!
//! Injects a self-invoking IIFE at the program top that overrides
//! `console.{log,info,warn,error,exception,table,trace,debug}` with no-ops, so any
//! debugger output produced by user code is silently swallowed.
//!
//! Options consumed: `disableConsoleOutput`.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::template::inject_prelude;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct DisableConsoleOutputTransform;

/// IIFE-wrapped helper that replaces each console method with a no-op. The wrapper makes
/// the helper resilient to later identifier renaming — it has no free identifiers (besides
/// `console` which is a global), so renaming passes won't touch its internals.
const TEMPLATE: &str = r"(function () {
    var globalObject;
    try { globalObject = Function('return this')(); }
    catch (e) { globalObject = typeof window !== 'undefined' ? window : (typeof globalThis !== 'undefined' ? globalThis : {}); }
    var c = globalObject.console = globalObject.console || {};
    var methods = ['log', 'warn', 'info', 'error', 'exception', 'table', 'trace', 'debug'];
    for (var i = 0; i < methods.length; i++) {
        c[methods[i]] = function () {};
    }
})();
";

impl TransformStage for DisableConsoleOutputTransform {
    fn name(&self) -> &'static str {
        "disable-console-output"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.disable_console_output {
            return Ok(());
        }
        inject_prelude(allocator, program, TEMPLATE)
    }
}
