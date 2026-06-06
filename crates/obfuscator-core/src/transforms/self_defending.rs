//! Self-defending transform — port of upstream's `SelfDefendingTemplate`.
//!
//! Upstream source: `custom-code-helpers/self-defending/templates/`
//!
//! Injects a guard at program top that re-defines `Function.prototype.toString` against
//! a probe function. If the code is beautified (whitespace inserted), the probe's
//! `toString` no longer matches its original regex, and the guard triggers an infinite
//! recursion that locks up the page — discouraging trivial reformatting.
//!
//! Options consumed: `selfDefending`.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::template::inject_prelude;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct SelfDefendingTransform;

/// Compact guard. Uses a regex test of its own `toString` output to detect beautification.
/// If the test fails the guard recurses, breaking the page.
const TEMPLATE: &str = r"(function () {
    var test = function () {
        var regExp = new RegExp('function *\\( *\\)');
        var result = regExp.test(test.toString());
        if (!result) {
            (function () { return true; }.constructor('while (true) {}').apply('counter'));
        }
        return result;
    };
    test();
})();
";

impl TransformStage for SelfDefendingTransform {
    fn name(&self) -> &'static str {
        "self-defending"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.self_defending {
            return Ok(());
        }
        inject_prelude(allocator, program, TEMPLATE)
    }
}
