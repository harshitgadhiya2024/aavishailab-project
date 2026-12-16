import { BASE, listPosts } from "@/lib/cms";
import { learnPages } from "@/lib/learn";
import { AUTHOR_NAME, SITE_NAME, SITE_URL } from "@/lib/seo";

/*
 * RSS 2.0 feed of blog posts, knowledge hub guides and Learn pages, newest
 * first, so feed readers and crawlers find new articles quickly. Linked from
 * the <head> of the site (layout.tsx) and from llms.txt.
 */

export const revalidate = 300;

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

type Item = { title: string; path: string; summary: string; date: string; category: string };

export async function GET() {
  const [blog, guides] = await Promise.all([listPosts("blog"), listPosts("guide")]);
  const items: Item[] = [
    ...blog.map((p) => ({ title: p.title, path: `${BASE.blog}/${p.slug}`, summary: p.excerpt, date: p.published_at ?? p.updated_at, category: "Blog" })),
    ...guides.map((p) => ({ title: p.title, path: `${BASE.guide}/${p.slug}`, summary: p.excerpt, date: p.published_at ?? p.updated_at, category: "Knowledge hub" })),
    ...learnPages.map((p) => ({ title: p.title, path: `/learn/${p.slug}`, summary: p.answer, date: `${p.published}T00:00:00Z`, category: "Learn" })),
  ]
    .filter((i) => i.date)
    .sort((a, b) => b.date.localeCompare(a.date));

  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">
<channel>
<title>${esc(SITE_NAME)}: blog, guides and explainers</title>
<link>${SITE_URL}</link>
<description>Endpoint security articles by ${esc(AUTHOR_NAME)} at Aavish AI Lab: product guides, plain-language explainers and blog posts.</description>
<language>en</language>
<atom:link href="${SITE_URL}/feed.xml" rel="self" type="application/rss+xml"/>
${items[0] ? `<lastBuildDate>${new Date(items[0].date).toUTCString()}</lastBuildDate>\n` : ""}${items
    .map(
      (i) => `<item>
<title>${esc(i.title)}</title>
<link>${SITE_URL}${i.path}</link>
<guid isPermaLink="true">${SITE_URL}${i.path}</guid>
<pubDate>${new Date(i.date).toUTCString()}</pubDate>
<category>${esc(i.category)}</category>
<description>${esc(i.summary || "")}</description>
</item>`,
    )
    .join("\n")}
</channel>
</rss>
`;

  return new Response(xml, { headers: { "Content-Type": "application/rss+xml; charset=utf-8" } });
}
