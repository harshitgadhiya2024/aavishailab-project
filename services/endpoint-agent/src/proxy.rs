//! The local forward proxy — a port of Python's `ProxyConnection`, using
//! `hyper` for HTTP/1.1 parsing (Content-Length/chunked/keep-alive
//! handling) instead of the hand-rolled text parsing the Python original
//! used. That's a deliberate, additional correctness win beyond
//! performance: the migration plan that motivated this rewrite
//! specifically calls out `buf += chunk` (O(n²), unbounded for requests)
//! and hand-parsed chunked re-framing as real bug classes in the
//! original. Delegating to hyper — the same HTTP engine every other Rust
//! service in this repo already trusts — removes that class of bug by
//! construction rather than by care.
//!
//! Structure mirrors hyper's own documented CONNECT-proxy pattern: the
//! outer listener serves each connection through `hyper::server::conn`,
//! whose service closure special-cases `Method::CONNECT` (send 200, then
//! take the upgraded raw duplex stream) from everything else (forward via
//! a client connection, one-transaction-per-request — matching
//! `_handle_http`'s model).

use crate::deps::Deps;
use crate::rules::effective_rule;
use bytes::Bytes;
use http_body_util::{BodyExt, Empty, Full};
use hyper::body::Incoming;
use hyper::server::conn::http1 as server_http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;

/// Not `hyper::Error`: a relayed download has to be able to fail on its
/// own terms — a malware block aborts the transfer (scan::ScannedDownload),
/// and hyper offers no way to construct one of its own errors.
pub type BodyError = Box<dyn std::error::Error + Send + Sync>;
pub type BoxBody = http_body_util::combinators::BoxBody<Bytes, BodyError>;

fn empty_body() -> BoxBody {
    Empty::<Bytes>::new().map_err(|never| match never {}).boxed()
}
pub(crate) fn full_body(data: impl Into<Bytes>) -> BoxBody {
    Full::new(data.into()).map_err(|never| match never {}).boxed()
}

/// True for accept(2) failures that say something about the moment rather
/// than about the listener.
///
/// This distinction is the whole reason the loop below does not simply
/// use `?`, and it was written after an agent took a Mac off the internet
/// for hours. `EMFILE` — the process is out of file descriptors — ended
/// the accept loop, `proxy::run` returned, and nothing restarted it. The
/// system proxy still pointed at the port the dead listener had been
/// serving, so every request in every browser failed with
/// `ERR_PROXY_CONNECTION_FAILED` until someone restarted the agent by
/// hand.
///
/// None of these say the listener is broken. `EMFILE`/`ENFILE` mean the
/// descriptor table is full *right now*, which a few closing connections
/// fix on their own; `ECONNABORTED` means one peer went away between the
/// SYN and the accept; `EINTR` means a signal arrived mid-call. The
/// connection that triggered any of them is lost either way — there is
/// nothing to retry for it — but the next one deserves to be accepted.
fn accept_error_is_transient(e: &std::io::Error) -> bool {
    matches!(
        e.raw_os_error(),
        Some(libc::EMFILE) | Some(libc::ENFILE) | Some(libc::ECONNABORTED) | Some(libc::EINTR) | Some(libc::ENOBUFS) | Some(libc::ENOMEM)
    )
}

pub async fn run(addr: SocketAddr, deps: Arc<Deps>) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(%addr, "local proxy listening");
    loop {
        let (stream, peer) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(e) if accept_error_is_transient(&e) => {
                // The sleep is not politeness, it is required. Under
                // EMFILE the failing accept returns instantly and the
                // socket stays readable, so a bare `continue` spins a
                // core at 100% and starves the very tasks whose
                // completion would free the descriptors it is waiting
                // for. 50ms is long enough to let those finish and short
                // enough to be invisible to whoever is browsing.
                tracing::warn!(error = %e, "accept failed, retrying — the proxy stays up");
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                continue;
            }
            Err(e) => return Err(e),
        };
        let deps = deps.clone();
        tokio::spawn(async move {
            let io = TokioIo::new(stream);
            let service = service_fn(move |req| handle(req, deps.clone()));
            if let Err(e) = server_http1::Builder::new().serve_connection(io, service).with_upgrades().await {
                tracing::debug!(error = %e, %peer, "connection error");
            }
        });
    }
}

async fn handle(req: Request<Incoming>, deps: Arc<Deps>) -> Result<Response<BoxBody>, hyper::Error> {
    if req.method() == Method::CONNECT {
        Ok(handle_connect(req, deps).await)
    } else {
        Ok(handle_plain_http(req, deps).await)
    }
}

pub fn split_host_port(authority: &str, default_port: u16) -> (String, u16) {
    if let Some((h, p)) = authority.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return (h.to_string(), port);
        }
    }
    (authority.to_string(), default_port)
}

async fn handle_connect(mut req: Request<Incoming>, deps: Arc<Deps>) -> Response<BoxBody> {
    let authority = match req.uri().authority() {
        Some(a) => a.to_string(),
        None => return status_response(StatusCode::BAD_REQUEST),
    };
    let (host, port) = split_host_port(&authority, 443);
    let er = effective_rule(&deps, &host).await;

    if er.action == "block" {
        tracing::info!(%host, reason = %er.reason, "BLOCK https");
        let kind = if er.category == "threat_intelligence" { "security" } else { "activity" };

        // A bare non-200 response to CONNECT can't carry a page — the
        // browser treats it as "the tunnel itself failed", not content.
        // The only way to show our own block page for an HTTPS site is to
        // terminate TLS and serve it as that site's "response", which
        // needs SSL Inspection on and a leaf for this host — but not for the
        // host to be off the bypass list; see `can_serve_block_page`.
        let can_show_block_page = deps.gate.intercepts() && deps.mitm.can_serve_block_page().await;
        let leaf = if can_show_block_page { deps.mitm.get_leaf(&host).await } else { None };

        if let Some(leaf) = leaf {
            let upgrade_fut = hyper::upgrade::on(&mut req);
            let (host2, er2) = (host.clone(), er.clone());
            let deps2 = deps.clone();
            tokio::spawn(async move {
                match upgrade_fut.await {
                    Ok(upgraded) => {
                        match crate::tls_proxy::serve_block_page(&deps2, TokioIo::new(upgraded), &host2, &leaf, &er2.reason, &er2.category).await {
                            // Recorded only when someone opened a page here —
                            // see is_page_request.
                            Ok(true) => deps2.reporter.record(&format!("https://{host2}"), &host2, "blocked", er2.as_rule_like(), "web_request", kind),
                            Ok(false) => tracing::debug!(host = %host2, "blocked a page part, not recorded"),
                            Err(e) => tracing::debug!(error = %e, host = %host2, "block-page MITM failed"),
                        }
                    }
                    Err(e) => tracing::debug!(error = %e, "CONNECT upgrade failed"),
                }
            });
            return status_response(StatusCode::OK);
        }
        // No block page possible (SSL inspection off): the tunnel is refused
        // before any request is seen, so this is the only moment to record.
        deps.reporter.record(&format!("https://{host}"), &host, "blocked", er.as_rule_like(), "web_request", kind);
        return status_response(StatusCode::FORBIDDEN);
    }

    let report_action = if er.action == "alert" { "alerted" } else { "allowed" };
    deps.reporter.record(&format!("https://{host}"), &host, report_action, er.as_rule_like(), "web_request", "activity");

    let should_mitm = deps.gate.intercepts() && deps.mitm.should_intercept(&host).await;
    let leaf = if should_mitm { deps.mitm.get_leaf(&host).await } else { None };

    let upgrade_fut = hyper::upgrade::on(&mut req);
    let host2 = host.clone();
    tokio::spawn(async move {
        match upgrade_fut.await {
            Ok(upgraded) => {
                let io = TokioIo::new(upgraded);
                let watcher = close_when_blocked(deps.clone(), host2.clone());
                let conn = async {
                    if let Some(leaf) = leaf {
                        crate::tls_proxy::serve_mitm(io, host2.clone(), port, leaf, deps).await
                    } else {
                        crate::tls_proxy::blind_tunnel(io, &host2, port).await
                    }
                };
                let result = tokio::select! {
                    r = conn => r,
                    () = watcher => {
                        tracing::info!(host = %host2, "closed an open connection to a site that is now blocked");
                        Ok(())
                    }
                };
                if let Err(e) = result {
                    tracing::debug!(error = %e, host = %host2, "tunnel ended");
                }
            }
            Err(e) => tracing::debug!(error = %e, "CONNECT upgrade failed"),
        }
    });

    status_response(StatusCode::OK)
}

/// Resolves once `host` becomes blocked while a connection to it is open,
/// so the caller can drop that connection. The browser then reconnects,
/// and the new CONNECT gets the block page. Never resolves otherwise.
async fn close_when_blocked(deps: Arc<Deps>, host: String) {
    let mut changes = deps.policy.changes();
    loop {
        if changes.changed().await.is_err() {
            return std::future::pending().await;
        }
        if effective_rule(&deps, &host).await.action == "block" {
            return;
        }
    }
}

/// Plain (non-TLS) HTTP: one request/response transaction per connection —
/// same model as CONNECT's MITM loop, just without the double TLS legs. A
/// browser reusing the underlying TCP connection for more requests just
/// opens a fresh one transparently; that's normal HTTP/1.1 behavior, not
/// an error.
async fn handle_plain_http(req: Request<Incoming>, deps: Arc<Deps>) -> Response<BoxBody> {
    let host = req.uri().host().unwrap_or("").to_string();
    if host.is_empty() {
        return status_response(StatusCode::BAD_REQUEST);
    }
    let port = req.uri().port_u16().unwrap_or(80);
    let path_and_query = req.uri().path_and_query().map(|pq| pq.as_str().to_string()).unwrap_or_else(|| "/".to_string());

    let er = effective_rule(&deps, &host).await;
    if er.action == "block" {
        tracing::info!(%host, reason = %er.reason, "BLOCK http");
        let kind = if er.category == "threat_intelligence" { "security" } else { "activity" };
        deps.reporter.record(&req.uri().to_string(), &host, "blocked", er.as_rule_like(), "web_request", kind);
        return html_response(StatusCode::FORBIDDEN, &block_page_html(&deps, &host, &er.reason, &er.category));
    }
    let report_action = if er.action == "alert" { "alerted" } else { "allowed" };
    deps.reporter.record(&req.uri().to_string(), &host, report_action, er.as_rule_like(), "web_request", "activity");

    match forward_plain_http(req, &host, port, &path_and_query, &deps).await {
        Ok(resp) => resp,
        Err(e) => {
            tracing::warn!(error = %e, %host, "upstream connect failed");
            status_response(StatusCode::BAD_GATEWAY)
        }
    }
}

/// Same download (malware) scanning as the MITM'd HTTPS path
/// (tls_proxy.rs's `relay_one`) — plain HTTP is a live download vector too
/// (older mirrors, internal tools, anything not on HTTPS), and it would be
/// a real gap to only screen encrypted traffic.
async fn forward_plain_http(req: Request<Incoming>, host: &str, port: u16, path_and_query: &str, deps: &Arc<Deps>) -> std::io::Result<Response<BoxBody>> {
    let stream = tokio::net::TcpStream::connect((host, port)).await?;
    let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream)).await.map_err(std::io::Error::other)?;
    tokio::spawn(async move {
        let _ = conn.await;
    });

    let (parts, body) = req.into_parts();
    let method = parts.method.clone();
    let path = parts.uri.path().to_string();

    let body_bytes = body.collect().await.map_err(std::io::Error::other)?.to_bytes();

    let mut upstream_req = Request::builder().method(method).uri(path_and_query);
    for (name, value) in parts.headers.iter() {
        upstream_req = upstream_req.header(name, value);
    }
    let upstream_req = upstream_req.body(full_body(body_bytes)).map_err(std::io::Error::other)?;

    let resp = sender.send_request(upstream_req).await.map_err(std::io::Error::other)?;
    let (resp_parts, resp_body) = resp.into_parts();

    let body = match crate::scan::screen_download(deps, host, &path, &parts, &resp_parts, resp_body).await {
        crate::scan::Screened::Relay(body) => body,
        crate::scan::Screened::Block(verdict) => {
            return Ok(html_response(StatusCode::FORBIDDEN, &block_page_html(deps, host, &verdict.reason, &verdict.category)));
        }
    };
    Ok(relayed_response(&resp_parts, body))
}

/// The upstream response's status and headers around `body`.
///
/// Content-Length is kept: the body is the upstream's own bytes, buffered
/// or streamed but never altered, so the length still holds — and it is
/// what lets the browser show a download's size and progress. Only
/// Transfer-Encoding goes, since hyper frames the body itself.
pub(crate) fn relayed_response(parts: &hyper::http::response::Parts, body: BoxBody) -> Response<BoxBody> {
    let mut builder = Response::builder().status(parts.status);
    for (name, value) in parts.headers.iter() {
        if name != hyper::header::TRANSFER_ENCODING {
            builder = builder.header(name, value);
        }
    }
    builder.body(body).unwrap()
}

pub fn status_response(status: StatusCode) -> Response<BoxBody> {
    Response::builder().status(status).body(empty_body()).unwrap()
}

pub fn html_response(status: StatusCode, html: &str) -> Response<BoxBody> {
    Response::builder().status(status).header("content-type", "text/html; charset=utf-8").body(full_body(html.to_string())).unwrap()
}

/// The company-branded block page. Kept as a thin wrapper over
/// `block_page::render` so the four call sites across proxy.rs and
/// tls_proxy.rs all pick up branding and escaping without each having to
/// reach into the cache themselves.
pub fn block_page_html(deps: &Deps, domain: &str, reason: &str, category: &str) -> String {
    crate::block_page::render(&deps.branding.get(), domain, reason, category)
}
