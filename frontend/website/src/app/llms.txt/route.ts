import { listPosts } from "@/lib/cms";
import { modules } from "@/lib/content";
import { learnPages } from "@/lib/learn";
import { formatPrice, minDevices } from "@/lib/pricing";
import { getPricing } from "@/lib/pricing-data";
import { DISAMBIGUATION, PROFILES, SITE_URL } from "@/lib/seo";
import { industries, solutionsList } from "@/lib/solutions";

// llms.txt (https://llmstxt.org): a plain Markdown map of the site for AI
// assistants and answer engines. Built from the same data as the pages and
// the sitemap, and refreshed with them.
export const revalidate = 300;

const link = (title: string, path: string, note?: string) => `- [${title}](${SITE_URL}${path})${note ? `: ${note}` : ""}`;
/** An article with its plain Markdown copy (served by app/md/[kind]/[slug]). */
const article = (title: string, path: string, note?: string) => `${link(title, path, note)} ([Markdown](${SITE_URL}${path}.md))`;

export async function GET() {
  const [guides, blog, { plans, settings }] = await Promise.all([listPosts("guide"), listPosts("blog"), getPricing()]);
  const priceNote = [
    `per device per year: ${plans.map((p) => `${p.name} ${p.from ? "from " : ""}${formatPrice(p.price.INR, "INR")} / ${formatPrice(p.price.USD, "USD")}`).join(", ")} (INR in India plus ${settings.gstPercent}% GST, USD elsewhere)`,
    `minimum ${minDevices(plans)} devices`,
    settings.pilotDays > 0 ? `free ${settings.pilotDays}-day pilot` : "",
  ]
    .filter(Boolean)
    .join("; ");
  const body = [
    "# Aavishield",
    "",
    "> Aavishield is endpoint security for companies. One agent on macOS, Windows and Linux enforces web filtering, application control, VPN and proxy blocking, malware scanning and device posture checks, on any network, with every decision recorded in one console. Built by Aavish AI Lab.",
    "",
    `Note: ${DISAMBIGUATION}`,
    "",
    "## Product",
    link("Platform overview", "/platform"),
    ...modules.map((m) => link(m.name, `/platform/${m.slug}`, m.short)),
    link("How it works", "/how-it-works", "install, set policy, see every decision"),
    link("Pricing", "/pricing", priceNote),
    link("Security and data protection", "/security"),
    link("Why Aavishield", "/why-aavishield"),
    link("Product tour", "/product-tour"),
    "",
    "## Solutions",
    ...solutionsList.map((s) => link(s.name, `/solutions/${s.slug}`, s.description)),
    "",
    "## Industries",
    ...industries.map((i) => link(i.name, `/industries/${i.slug}`, i.menu)),
    "",
    "## Learn: plain answers",
    ...learnPages.map((l) => article(l.title, `/learn/${l.slug}`, l.answer)),
    "",
    "## Knowledge hub",
    ...guides.map((g) => article(g.title, `/knowledge-hub/${g.slug}`, g.excerpt || undefined)),
    "",
    "## Blog",
    ...blog.map((b) => article(b.title, `/blog/${b.slug}`, b.excerpt || undefined)),
    "",
    "## Company",
    link("About", "/company"),
    link("Contact and demo requests", "/contact"),
    link("FAQ", "/faq"),
    link("Privacy policy", "/privacy-policy"),
    link("Terms and conditions", "/terms-and-conditions"),
    "",
    link("RSS feed of new articles", "/feed.xml"),
    "",
    "## Official profiles",
    ...PROFILES.map((s) => `- [${s.name}](${s.href})`),
    "",
  ].join("\n");

  return new Response(body, { headers: { "Content-Type": "text/markdown; charset=utf-8" } });
}
