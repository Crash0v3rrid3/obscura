//! Debug-protection transform — port of upstream's `DebugProtection*` helpers.
//!
//! Upstream source: `custom-code-helpers/debug-protection/templates/`
//!
//! Injects an anti-debugger guard at program top. The guard:
//! * Runs `debugger` in an infinite loop if a function constructor "debugger" test
//!   succeeds (devtools open).
//! * If `debugProtectionInterval > 0`, also schedules the check on a `setInterval` so the
//!   guard repeats while the page is open.
//!
//! Options consumed: `debugProtection`, `debugProtectionInterval`.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::template::inject_prelude_owned;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct DebugProtectionTransform;

fn template(interval_ms: u32) -> String {
    let interval_part =
        if interval_ms > 0 { format!("setInterval(check, {interval_ms});") } else { String::new() };
    format!(
        r"(function () {{
    var check = function () {{
        var startTime = +new Date();
        try {{
            debugger;
        }} catch (e) {{}}
        if (+new Date() - startTime > 100) {{
            (function () {{ while (true) {{ debugger; }} }})();
        }}
    }};
    check();
    {interval_part}
}})();
"
    )
}

impl TransformStage for DebugProtectionTransform {
    fn name(&self) -> &'static str {
        "debug-protection"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.debug_protection {
            return Ok(());
        }
        let src = template(ctx.options.debug_protection_interval);
        inject_prelude_owned(allocator, program, &src)
    }
}
