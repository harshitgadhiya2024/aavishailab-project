//! The page an employee actually sees when something is blocked.
//!
//! Two things this module exists for, both of which the previous inline
//! `format!` got wrong:
//!
//! 1. **It is the company's decision, shown by us.** The org's name, logo and
//!    its own message come from the server (`/internal/agent/branding`) and
//!    are cached here; the headline is "Blocked by <company>", so it reads
//!    like policy rather than malware. The Aavishield logo heads the card and
//!    the footer says "Protected by Aavishield", so the page is recognisably
//!    ours on every platform.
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

/// The company's name as last fetched, for places that have no `Deps` to
/// hand, such as the app-control notification. Empty until the first fetch.
static COMPANY_NAME: RwLock<String> = RwLock::new(String::new());

pub fn company_name() -> String {
    COMPANY_NAME.read().map(|n| n.clone()).unwrap_or_default()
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
                if let Ok(mut name) = COMPANY_NAME.write() {
                    *name = branding.company_name.trim().to_string();
                }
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
main{width:100%;max-width:520px;background:var(--card);border:1px solid var(--line);border-top:3px solid var(--brand);border-radius:8px;box-shadow:0 1px 2px rgba(0,0,0,.04),0 16px 40px -16px rgba(0,0,0,.16);overflow:hidden}
.top{display:flex;align-items:center;justify-content:space-between;gap:16px;padding:16px 36px;border-bottom:1px solid var(--line)}
.brand{display:block;height:24px;width:auto}
.brand .word{fill:var(--ink)}
.product{font-size:10.5px;letter-spacing:.1em;text-transform:uppercase;color:var(--muted);white-space:nowrap}
.logo{display:block;max-height:28px;max-width:140px}
.inner{padding:30px 36px 30px}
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
footer{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;padding:14px 36px;border-top:1px solid var(--line);background:var(--sunken);font-size:10.5px;letter-spacing:.08em;text-transform:uppercase;color:var(--faint)}
.by{display:inline-flex;align-items:center;gap:7px;color:var(--muted)}
.by svg{height:14px;width:auto}
@media (max-width:480px){.top{padding:14px 22px}.inner{padding:24px 22px 24px}footer{padding:14px 22px}h1{font-size:25px}.row{flex-direction:column;gap:4px}dt{flex:none}.help{flex-wrap:wrap}.btn{width:100%;justify-content:center}}
"#;

/// The Aavishield logo (mark + word), as the website draws it. Inline because
/// this page may not fetch anything; the word's colour comes from the page
/// (`.brand .word`) so it reads in light and dark mode.
/// Regenerate with scripts/brand/make-lockup-svg.py.
const LOCKUP_SVG: &str = include_str!("../assets/logo-lockup.svg");

/// The orange shield mark on its own, for the "Protected by" footer line.
const MARK_SVG: &str = r##"<svg viewBox="446 445 181 190" aria-hidden="true"><path fill="#FF7000" d="M588.666,552.478c2.711-3.8,5.051-7.745,6.998-11.808.407-.849.804-1.707,1.185-2.566,5.464-12.309,8.234-25.816,8.234-40.148v-30.421l-7.391.002h-.008c-6.677,0-13.871-1.925-16.61-16.175l-1.151-5.996h-86.475l-.963,6.268c-1.478,9.623-6.4,14.406-16.459,15.992l-6.239.984v37.629c0,11.684,2.264,22.657,6.731,32.614,2.43,5.419,5.45,10.499,9.004,15.157l-38.859,79.965,11.238.495c1.684.073,3.355.111,5.024.111,26.882-.002,51.776-9.639,74.141-28.69,22.504,19.084,47.642,28.741,74.866,28.741,1.176,0,2.359-.019,3.544-.054l11.199-.342-38.01-81.759ZM470.107,619.551l26.226-53.969,29.937,30.07c-17.419,14.531-35.926,22.431-56.163,23.9ZM547.81,595.601l25.162-25.605-6.64-14.33-29.311,29.835-37.341-37.507c-3.925-4.521-7.182-9.63-9.676-15.189-3.607-8.042-5.436-16.98-5.436-26.565v-25.439c10.64-3.274,17.805-10.293,21.082-20.654h62.429c3.795,11.81,11.463,19.194,22.224,21.44v16.369c0,12.253-2.343,23.742-6.966,34.157-.323.728-.657,1.452-1,2.17-.352.735-.727,1.464-1.111,2.19l-23.033-49.545h-41.873l-19.561,43.772c1.848,4.633,5.348,9.299,8.989,13.496l19.959-42.488h23.058l17.216,37.031.022-.01,12.079,26.068.009-.009,25.441,54.723c-20.113-1.681-38.479-9.583-55.721-23.91Z"/></svg>"##;

/// The "no entry" mark above the heading.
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

/// A category as a person reads it. Policies send slugs ("social_media",
/// "domain"); a name a person wrote ("Malware Protection") is kept as is.
fn category_label(category: &str) -> String {
    let c = category.trim();
    match c {
        "" => "Company policy".to_string(),
        "domain" => "Blocked website".to_string(),
        "url_category" => "Website category".to_string(),
        _ if c.contains('_') || c.chars().all(|ch| ch.is_ascii_lowercase() || ch == '-') => {
            let words = c.replace(['_', '-'], " ");
            let mut chars = words.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
        _ => c.to_string(),
    }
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
    let category = escape(&category_label(category));

    let heading = if company.is_empty() {
        "Access blocked".to_string()
    } else {
        format!("Blocked by {company}")
    };

    // Header: the Aavishield logo, and on the right the company's own logo
    // when it has one (sized so a large source image can't push the card
    // off-screen), otherwise what this page is.
    let right = if branding.logo_url.is_empty() {
        "<span class=\"product mono\">Secure web gateway</span>".to_string()
    } else {
        let src = escape(&branding.logo_url);
        let alt = if company.is_empty() { "Company logo".to_string() } else { company.clone() };
        format!("<img class=\"logo\" src=\"{src}\" alt=\"{alt}\">")
    };
    let brand = LOCKUP_SVG.replacen("<svg ", "<svg class=\"brand\" ", 1);
    let top = format!("<header class=\"top\">{brand}{right}</header>");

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

    let policy = if company.is_empty() {
        "Your organization's security policy".to_string()
    } else {
        format!("{company} security policy")
    };
    let footer = format!("<span>{policy}</span><span class=\"by\">Protected by {MARK_SVG}Aavishield</span>");

    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>{heading}</title><style>{STYLE}</style></head><body><main>{top}<div class="inner">{ICON}<p class="eyebrow mono">Site blocked</p><h1>{heading}</h1><p class="lead">This site is not permitted on this device.</p><dl><div class="row"><dt class="mono">Site</dt><dd class="mono">{domain}</dd></div><div class="row"><dt class="mono">Reason</dt><dd>{reason}</dd></div><div class="row"><dt class="mono">Category</dt><dd>{category}</dd></div></dl><p class="note">{closing}</p>{contact}</div><footer class="mono">{footer}</footer></main></body></html>"#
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
    fn test_headline_is_the_company_and_the_page_carries_our_logo() {
        let html = render(&branded(), "chatgpt.com", "Not approved", "AI tools");
        assert!(html.contains("<title>Blocked by Acme Corp</title>"));
        assert!(html.contains("<h1>Blocked by Acme Corp</h1>"));
        assert!(html.contains("Acme Corp security policy"));
        assert!(html.contains("Protected by"));
        assert!(html.contains("<svg class=\"brand\""));
        // The company's own logo sits beside ours.
        assert!(html.contains("src=\"https://cdn.example.com/acme.png\""));
    }

    #[test]
    fn test_category_slugs_read_as_words() {
        assert_eq!(category_label("social_media"), "Social media");
        assert_eq!(category_label("gambling"), "Gambling");
        assert_eq!(category_label("domain"), "Blocked website");
        assert_eq!(category_label("url_category"), "Website category");
        assert_eq!(category_label("Malware Protection"), "Malware Protection");
        assert_eq!(category_label(""), "Company policy");
    }

    /// The page may not fetch anything: our logo is inline, never a URL.
    #[test]
    fn test_our_logo_is_inline() {
        let html = render(&Branding::default(), "chatgpt.com", "Not approved", "AI tools");
        assert!(html.contains("aria-label=\"Aavishield\""));
        assert!(!html.contains("aavishield.com/"));
        assert!(html.contains("Secure web gateway"));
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
