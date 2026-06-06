//! Domain-lock transform — port of upstream's `DomainLockTemplate`.
//!
//! Upstream source: `custom-code-helpers/domain-lock/templates/`
//!
//! Injects a runtime hostname check. If `window.location.hostname` doesn't match any
//! entry in the `domainLock` list (after applying upstream's leading-dot wildcard rule),
//! the script redirects to `domainLockRedirectUrl`.
//!
//! Options consumed: `domainLock`, `domainLockRedirectUrl`.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::template::inject_prelude_owned;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct DomainLockTransform;

fn template(domains: &[String], redirect: &str) -> String {
    let json_domains = serde_json::to_string(domains).unwrap_or_else(|_| "[]".to_string());
    let json_redirect = serde_json::to_string(redirect).unwrap_or_else(|_| "\"\"".to_string());
    // Match upstream's leading-dot rule: ".example.com" matches "example.com" and any
    // subdomain; "example.com" matches only that exact hostname.
    format!(
        r"(function () {{
    if (typeof window === 'undefined' || !window.location) return;
    var hostname = window.location.hostname || '';
    var allowed = {json_domains};
    var ok = false;
    for (var i = 0; i < allowed.length; i++) {{
        var d = allowed[i];
        if (d.charAt(0) === '.') {{
            if (hostname === d.slice(1) || hostname.indexOf(d, hostname.length - d.length) !== -1) {{
                ok = true; break;
            }}
        }} else if (hostname === d) {{
            ok = true; break;
        }}
    }}
    if (!ok) {{
        window.location.replace({json_redirect});
    }}
}})();
"
    )
}

impl TransformStage for DomainLockTransform {
    fn name(&self) -> &'static str {
        "domain-lock"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if ctx.options.domain_lock.is_empty() {
            return Ok(());
        }
        let src = template(&ctx.options.domain_lock, &ctx.options.domain_lock_redirect_url);
        inject_prelude_owned(allocator, program, &src)
    }
}
