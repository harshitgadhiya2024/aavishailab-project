import { BASE, getPost, type ContentKind } from "@/lib/cms";
import { getLearnPage } from "@/lib/learn";
import { AUTHOR_NAME, SITE_URL } from "@/lib/seo";

/*
 * Plain Markdown copies of guides, blog posts and Learn pages, for AI tools
 * that read clean text more easily than HTML. next.config.ts rewrites the
 * public addresses (/knowledge-hub/<slug>.md, /blog/<slug>.md and
 * /learn/<slug>.md) here. Each copy points back to its HTML page as the
 * canonical version, so search engines index the page, not the copy.
 */

export const revalidate = 300;

const KINDS: Record<string, ContentKind | "learn"> = { guide: "guide", blog: "blog", learn: "learn" };

const day = (iso?: string | null) => (iso ? iso.slice(0, 10) : "");

function markdown(canonical: string, body: string) {
  return new Response(body, {
    headers: {
      "Content-Type": "text/markdown; charset=utf-8",
      Link: `<${canonical}>; rel="canonical"`,
      "X-Robots-Tag": "noindex",
    },
  });
}

export async function GET(_req: Request, ctx: RouteContext<"/md/[kind]/[slug]">) {
  const { kind, slug } = await ctx.params;
  const k = KINDS[kind];
  if (!k) return new Response("Not found", { status: 404 });

  if (k === "learn") {
    const p = getLearnPage(slug);
    if (!p) return new Response("Not found", { status: 404 });
    const url = `${SITE_URL}/learn/${p.slug}`;
    const text = [
      `# ${p.title}`,
      "",
      `> ${p.answer}`,
      "",
      `Source: ${url} · By ${AUTHOR_NAME} · Updated ${p.updated}`,
      "",
      p.body.trim(),
      "",
      "## Common questions",
      "",
      ...p.faqs.flatMap((f) => [`### ${f.q}`, "", f.a, ""]),
    ].join("\n");
    return markdown(url, text);
  }

  const found = await getPost(k, slug);
  if (!found) return new Response("Not found", { status: 404 });
  const { post } = found;
  const url = `${SITE_URL}${BASE[k]}/${post.slug}`;
  const text = [
    `# ${post.title}`,
    "",
    ...(post.excerpt ? [`> ${post.excerpt}`, ""] : []),
    `Source: ${url} · By ${AUTHOR_NAME} · Updated ${day(post.updated_at || post.published_at)}`,
    "",
    post.body.trim(),
    "",
  ].join("\n");
  return markdown(url, text);
}
