#!/usr/bin/env node
/*
 * Tell Bing, Yandex and the other IndexNow engines that pages changed, so
 * they recrawl now instead of whenever they next read the sitemap.
 *
 * Run after a deploy (and after the CMS pages have refreshed, about five
 * minutes for blog and knowledge hub):
 *
 *   node frontend/website/scripts/indexnow.mjs            # every URL in both sitemaps
 *   node frontend/website/scripts/indexnow.mjs URL ...    # just these URLs
 *
 * The key is public by design: IndexNow checks that https://<host>/<key>.txt
 * returns it, which proves the request comes from the site's owner. The same
 * file is in frontend/website/public and frontend/docs/public.
 */

const KEY = "58f5875e82ec54f11c82b126119ef995";
const SITES = ["https://aavishield.com", "https://docs.aavishield.com"];
const UA = "Mozilla/5.0 (compatible; AavishieldIndexNow/1.0)";

async function sitemapUrls(site) {
  const res = await fetch(`${site}/sitemap.xml`, { headers: { "User-Agent": UA } });
  if (!res.ok) throw new Error(`${site}/sitemap.xml: HTTP ${res.status}`);
  const xml = await res.text();
  return [...xml.matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => m[1].trim()).filter((u) => !/\.(png|jpe?g|webp|gif|svg)$/i.test(u));
}

async function submit(site, urls) {
  if (!urls.length) return;
  const host = new URL(site).host;
  const res = await fetch("https://api.indexnow.org/indexnow", {
    method: "POST",
    headers: { "Content-Type": "application/json; charset=utf-8", "User-Agent": UA },
    body: JSON.stringify({ host, key: KEY, keyLocation: `${site}/${KEY}.txt`, urlList: urls }),
  });
  // 200 and 202 both mean accepted; 422 means a URL does not belong to the host.
  console.log(`${host}: ${urls.length} URLs -> HTTP ${res.status} ${res.status === 200 || res.status === 202 ? "accepted" : await res.text()}`);
}

const args = process.argv.slice(2);
for (const site of SITES) {
  const host = new URL(site).host;
  const urls = args.length ? args.filter((u) => new URL(u).host === host) : await sitemapUrls(site);
  await submit(site, [...new Set(urls)]);
}
