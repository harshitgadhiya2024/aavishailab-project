//! The page an employee actually sees when something is blocked.
//!
//! Two things this module exists for, both of which the previous inline
//! `format!` got wrong:
//!
//! 1. **It is the company's page, not ours.** The org's name, logo and its
//!    own message come from the server (`/internal/agent/branding`) and are
//!    cached here. A block page that says "Aavishield" to an employee who
//!    has never heard of Aavishield reads like malware; one that carries
//!    their employer's name reads like policy.
//!
//! 2. **Everything interpolated is escaped.** `domain` and `reason` reach
//!    this from the network and from server-supplied policy text. The
//!    previous version substituted both raw into HTML, so a host like
//!    `x.com/<script>…` rendered as live markup in a page served from the
//!    blocked origin's own security context. Escaping happens here, once,
//!    rather than at each of the four call sites.

use crate::http_client::AgentClient;
use serde::Deserialize;
use std::sync::Arc;
use std::sync::RwLock;
use std::time::Duration;

/// Branding changes about as often as a company rebrands. Re-read on the
/// same cadence as the MITM config so the two org-level fetches stay
/// together rather than adding another independent timer.
pub const REFRESH_INTERVAL: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Branding {
    /// The employer's name. Empty until the first successful fetch, which is
    /// why `render` falls back to neutral wording rather than a placeholder.
    #[serde(default)]
    pub company_name: String,
    #[serde(default)]
    pub logo_url: String,
    /// Optional message the company writes itself — "raise a ticket in
    /// ServiceNow", "ask #it-helpdesk". Replaces the generic closing line.
    #[serde(default)]
    pub message: String,
    /// Who to contact. Rendered as a mailto when it looks like an address.
    #[serde(default)]
    pub support_contact: String,
}

pub struct BrandingCache {
    client: AgentClient,
    current: RwLock<Branding>,
}

impl BrandingCache {
    pub fn new(client: AgentClient) -> Self {
        Self { client, current: RwLock::new(Branding::default()) }
    }

    pub fn get(&self) -> Branding {
        self.current.read().map(|b| b.clone()).unwrap_or_default()
    }

    pub async fn refresh(&self) {
        let Ok(resp) = self.client.get("/internal/agent/branding").await else { return };
        if !resp.status().is_success() {
            return;
        }
        match resp.json::<Branding>().await {
            Ok(branding) => {
                if let Ok(mut slot) = self.current.write() {
                    *slot = branding;
                }
            }
            Err(e) => tracing::debug!(error = %e, "branding response unparseable"),
        }
    }

    pub async fn loop_refresh(self: Arc<Self>, interval: Duration) {
        loop {
            tokio::time::sleep(interval).await;
            self.refresh().await;
        }
    }
}

/// Minimal HTML-text escaping.
///
/// Covers the five characters that can break out of either element text or a
/// double/single-quoted attribute value, which is every context this module
/// interpolates into. Deliberately hand-rolled rather than pulling a crate in
/// for five replacements in a file that is otherwise dependency-light.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// The page's stylesheet, in the Aavishield console style: off-white page with
/// the website's faded dot field behind the card, white card with hairline borders, orange (#FF7000) accent, mono
/// uppercase labels with the square "pixel" marker, light heavy-tracked
/// heading. Follows the OS dark mode with the console's dark palette.
///
/// Everything is inline and system fonts only: the page is served on the
/// blocked site's own origin, so it must not fetch fonts or styles from
/// anywhere (those requests could themselves be blocked, or leak).
const STYLE: &str = r#"
:root{--bg:#FAFAFA;--card:#FFFFFF;--sunken:#F4F4F5;--line:#E7E7E8;--ink:#0B0B0D;--body:#3F3F46;--muted:#71717A;--faint:#A1A1AA;--brand:#FF7000;--brand-dark:#E56400;--brand-ink:#E56400;--tint:#FFF1E5;--dot:rgba(11,11,13,.13);color-scheme:light dark}
@media (prefers-color-scheme:dark){:root{--bg:#09090B;--card:#121215;--sunken:#0E0E11;--line:#262629;--ink:#F4F4F5;--body:#D4D4D8;--muted:#A1A1AA;--faint:#71717A;--brand-ink:#FF8B33;--tint:#3A2312;--dot:rgba(255,255,255,.12)}}
*{box-sizing:border-box}
html,body{margin:0}
body{min-height:100vh;display:flex;align-items:center;justify-content:center;padding:32px 16px;background:var(--bg);font-family:Inter,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;color:var(--body);-webkit-font-smoothing:antialiased}
body::before{content:"";position:fixed;inset:0;z-index:-1;pointer-events:none;background-image:radial-gradient(var(--dot) 1px,transparent 1px);background-size:22px 22px;-webkit-mask-image:radial-gradient(ellipse 70% 60% at 50% 45%,#000 30%,transparent 75%);mask-image:radial-gradient(ellipse 70% 60% at 50% 45%,#000 30%,transparent 75%)}
.mono{font-family:ui-monospace,"SF Mono","Cascadia Mono",Menlo,Consolas,monospace}
main{width:100%;max-width:520px;background:var(--card);border:1px solid var(--line);border-radius:8px;box-shadow:0 1px 2px rgba(0,0,0,.04),0 16px 40px -16px rgba(0,0,0,.16);overflow:hidden}
.inner{padding:36px 36px 30px}
.logo{display:block;max-height:40px;max-width:180px;margin:0 0 26px}
.icon{width:44px;height:44px;border-radius:6px;background:var(--tint);display:flex;align-items:center;justify-content:center;margin:0 0 24px}
.eyebrow{display:flex;align-items:center;gap:8px;margin:0 0 12px;font-size:11px;letter-spacing:.12em;text-transform:uppercase;color:var(--brand-ink)}
.eyebrow::before{content:"";width:6px;height:6px;background:var(--brand)}
h1{margin:0 0 10px;font-size:30px;line-height:1.1;font-weight:500;letter-spacing:-.035em;color:var(--ink)}
.lead{margin:0 0 26px;font-size:15px;line-height:1.6}
dl{margin:0 0 24px;border:1px solid var(--line);border-radius:6px;background:var(--sunken)}
.row{display:flex;gap:16px;padding:12px 14px;border-top:1px solid var(--line)}
.row:first-child{border-top:0}
dt{flex:0 0 84px;padding-top:2px;font-size:10.5px;font-weight:500;letter-spacing:.08em;text-transform:uppercase;color:var(--muted)}
dd{margin:0;flex:1;min-width:0;font-size:14px;line-height:1.45;color:var(--ink);overflow-wrap:anywhere}
.note{margin:0;font-size:14px;line-height:1.6}
.help{display:flex;align-items:center;gap:14px;margin-top:18px;padding:14px;border:1px solid var(--line);border-radius:6px}
.help-icon{flex:none;width:36px;height:36px;border-radius:6px;background:var(--tint);display:flex;align-items:center;justify-content:center}
.help-text{flex:1;min-width:0}
.help-label{margin:0 0 3px;font-size:10.5px;font-weight:500;letter-spacing:.08em;text-transform:uppercase;color:var(--muted)}
.help-value{margin:0;font-size:14px;line-height:1.45;color:var(--ink);overflow-wrap:anywhere}
.btn{flex:none;display:inline-flex;align-items:center;gap:8px;padding:10px 14px;border-radius:6px;background:var(--brand);color:#fff;text-decoration:none;font-size:12px;font-weight:500;letter-spacing:.06em;text-transform:uppercase;white-space:nowrap}
.btn:hover{background:var(--brand-dark)}
.btn:focus-visible{outline:2px solid var(--brand);outline-offset:2px}
footer{padding:14px 36px;border-top:1px solid var(--line);font-size:10.5px;letter-spacing:.08em;text-transform:uppercase;color:var(--faint)}
@media (max-width:480px){.inner{padding:28px 22px 24px}footer{padding:14px 22px}h1{font-size:25px}.row{flex-direction:column;gap:4px}dt{flex:none}.help{flex-wrap:wrap}.btn{width:100%;justify-content:center}}
"#;

/// The "no entry" mark shown when the company has no logo.
const ICON: &str = r##"<div class="icon" aria-hidden="true"><svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#FF7000" stroke-width="2.2" stroke-linecap="square"><circle cx="12" cy="12" r="9"/><path d="M5.7 5.7l12.6 12.6"/></svg></div>"##;

/// Envelope shown in the IT support panel.
const MAIL_ICON: &str = r##"<div class="help-icon" aria-hidden="true"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#FF7000" stroke-width="2" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="1"/><path d="M3 7l9 6 9-6"/></svg></div>"##;

/// Percent-encodes a value for a mailto query (RFC 6068). Everything outside
/// the unreserved set is encoded, so the result is also safe inside an HTML
/// attribute without further escaping.
fn mailto_encode(s: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 0x0F)]));
        }
    }
    out
}

/// Renders the block page.
///
/// `category` is the kind of block ("Malware
/// Protection", a URL category) and is shown as supporting detail rather than
/// the headline — the employee's first question is "why can't I open this",
/// not "which subsystem stopped it".
pub fn render(branding: &Branding, domain: &str, reason: &str, category: &str) -> String {
    let company = escape(&branding.company_name);
    // The pre-filled email names the blocked site so IT knows what is asked.
    let subject = mailto_encode(&format!("Access request: {domain}"));
    let domain = escape(domain);
    let reason = escape(reason);
    let category = escape(category);

    let heading = if company.is_empty() {
        "Access blocked".to_string()
    } else {
        format!("Blocked by {company}")
    };

    // The company's logo when it has one (sized so a large source image can't
    // push the card off-screen), otherwise a neutral "no entry" mark.
    let mark = if branding.logo_url.is_empty() {
        ICON.to_string()
    } else {
        let src = escape(&branding.logo_url);
        let alt = if company.is_empty() { "Company logo".to_string() } else { company.clone() };
        format!("<img class=\"logo\" src=\"{src}\" alt=\"{alt}\">")
    };

    let closing = if branding.message.is_empty() {
        "If you believe this is a mistake, contact your IT administrator.".to_string()
    } else {
        escape(&branding.message)
    };

    let contact = if branding.support_contact.is_empty() {
        String::new()
    } else {
        let c = escape(&branding.support_contact);
        if branding.support_contact.contains('@') && !branding.support_contact.contains(' ') {
            format!(
                "<div class=\"help\">{MAIL_ICON}<div class=\"help-text\">\
<p class=\"help-label mono\">IT support</p><p class=\"help-value\">{c}</p></div>\
<a class=\"btn mono\" href=\"mailto:{c}?subject={subject}\">Request access</a></div>"
            )
        } else {
            format!(
                "<div class=\"help\">{MAIL_ICON}<div class=\"help-text\">\
<p class=\"help-label mono\">IT support</p><p class=\"help-value\">{c}</p></div></div>"
            )
        }
    };

    let footer = if company.is_empty() {
        "Your organization's security policy".to_string()
    } else {
        format!("{company} security policy")
    };

    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>{heading}</title><style>{STYLE}</style></head><body><main><div class="inner">{mark}<p class="eyebrow mono">Site blocked</p><h1>{heading}</h1><p class="lead">This site is not permitted on this device.</p><dl><div class="row"><dt class="mono">Site</dt><dd class="mono">{domain}</dd></div><div class="row"><dt class="mono">Reason</dt><dd>{reason}</dd></div><div class="row"><dt class="mono">Category</dt><dd>{category}</dd></div></dl><p class="note">{closing}</p>{contact}</div><footer class="mono">{footer}</footer></main></body></html>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn branded() -> Branding {
        Branding {
            company_name: "Acme Corp".into(),
            logo_url: "https://cdn.example.com/acme.png".into(),
            message: "Raise a ticket in ServiceNow.".into(),
            support_contact: "it@acme.com".into(),
        }
    }

    #[test]
    fn test_renders_the_company_name_not_the_vendor_name() {
        let html = render(&branded(), "chatgpt.com", "Not approved", "AI tools");
        assert!(html.contains("Blocked by Acme Corp"));
        assert!(html.contains("Acme Corp security policy"));
        assert!(!html.contains("Aavishield"));
    }

    #[test]
    fn test_falls_back_to_neutral_wording_before_branding_arrives() {
        let html = render(&Branding::default(), "chatgpt.com", "Not approved", "AI tools");
        assert!(html.contains("Access blocked"));
        // Our own static text, interpolated as-is — only untrusted values are escaped.
        assert!(html.contains("Your organization's security policy"));
        assert!(!html.contains("<img"));
    }

    /// The regression this module was written for: a hostile or merely odd
    /// host/reason must never reach the page as live markup.
    #[test]
    fn test_escapes_every_interpolated_field() {
        let html = render(
            &Branding::default(),
            "evil.com/<script>alert(1)</script>",
            "<img src=x onerror=alert(2)>",
            "a\"b",
        );
        assert!(!html.contains("<script>alert(1)"));
        assert!(!html.contains("<img src=x"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("a&quot;b"));
    }

    #[test]
    fn test_escapes_company_supplied_branding_too() {
        let branding = Branding {
            company_name: "Acme <b>Corp</b>".into(),
            logo_url: "https://x/\"onerror=\"alert(1)".into(),
            ..Default::default()
        };
        let html = render(&branding, "x.com", "r", "c");
        assert!(!html.contains("<b>Corp</b>"));
        assert!(!html.contains("\"onerror=\""));
    }

    #[test]
    fn test_support_contact_becomes_a_mailto_only_when_it_is_an_address() {
        let html = render(&branded(), "x.com", "r", "c");
        assert!(html.contains("mailto:it@acme.com"));

        let mut b = branded();
        b.support_contact = "Ask the IT desk on floor 3".into();
        let html = render(&b, "x.com", "r", "c");
        assert!(!html.contains("mailto:"));
        assert!(html.contains("Ask the IT desk on floor 3"));
    }

    #[test]
    fn test_request_access_email_names_the_blocked_site() {
        let html = render(&branded(), "chatgpt.com", "r", "c");
        assert!(html.contains("mailto:it@acme.com?subject=Access%20request%3A%20chatgpt.com"));

        // A hostile host can't break out of the href or add mailto fields.
        let html = render(&branded(), "x.com\"&bcc=a@b.c<", "r", "c");
        assert!(html.contains("subject=Access%20request%3A%20x.com%22%26bcc%3Da%40b.c%3C"));
        assert!(!html.contains("&bcc="));
    }

    #[test]
    fn test_custom_message_replaces_the_generic_closing_line() {
        let html = render(&branded(), "x.com", "r", "c");
        assert!(html.contains("Raise a ticket in ServiceNow."));
        assert!(!html.contains("contact your IT administrator"));
    }
}
