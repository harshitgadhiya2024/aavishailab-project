/**
 * Canonical origin for every canonical tag, Open Graph URL, JSON-LD id,
 * sitemap entry and robots line. Pages are prerendered, so this is baked in
 * at build time: rebuild after changing it. Override with NEXT_PUBLIC_SITE_URL
 * (no trailing slash) for staging builds.
 */
export const SITE_URL = (process.env.NEXT_PUBLIC_SITE_URL ?? "https://aavishield.com").replace(/\/+$/, "");
export const SITE_NAME = "Aavishield";

/** The RSS feed (app/feed.xml), for <head> on the home page and article indexes. */
export const FEED_ALTERNATE = { "application/rss+xml": [{ url: "/feed.xml", title: "Aavishield: blog, guides and explainers" }] };

/**
 * Other products share the name (an Ayurvedic supplement is also sold as
 * "Aavishield"), so the structured data says plainly which one this is.
 */
export const DISAMBIGUATION =
  "Aavishield is endpoint security software for company laptops and desktops, made by Aavish AI Lab LLP in India. It is not related to any health supplement or other product sold under the Aavishield name.";

/** Official profiles: linked in the footer and listed as Organization `sameAs`. */
export const SOCIAL = [
  { name: "LinkedIn", href: "https://www.linkedin.com/company/aavishield/" },
  { name: "X", href: "https://x.com/aavishield" },
  { name: "Instagram", href: "https://www.instagram.com/aavishield/" },
  { name: "YouTube", href: "https://www.youtube.com/@Aavishield" },
  { name: "G2", href: "https://www.g2.com/products/aavishield/reviews" },
] as const;

/** Renders a JSON-LD block. `<` is escaped so content can't close the script tag. */
export function JsonLd({ data }: { data: Record<string, unknown> }) {
  return (
    <script
      type="application/ld+json"
      dangerouslySetInnerHTML={{ __html: JSON.stringify(data).replace(/</g, "\\u003c") }}
    />
  );
}

export function faqLd(items: { q: string; a: string }[]) {
  return {
    "@context": "https://schema.org",
    "@type": "FAQPage",
    mainEntity: items.map((f) => ({ "@type": "Question", name: f.q, acceptedAnswer: { "@type": "Answer", text: f.a } })),
  };
}

export function breadcrumbLd(trail: { name: string; path: string }[]) {
  return {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: trail.map((t, i) => ({ "@type": "ListItem", position: i + 1, name: t.name, item: `${SITE_URL}${t.path}` })),
  };
}

/**
 * A page title that fits in about 60 characters in search results. The
 * layout adds " | Aavishield"; skip it when the title already names the
 * brand or would run long with it. Used for CMS titles, which are edited in
 * superadmin and can be any length.
 */
export function fitTitle(title: string): string | { absolute: string } {
  return title.includes(SITE_NAME) || title.length + SITE_NAME.length + 3 > 60 ? { absolute: title } : title;
}

/**
 * The company behind Aavishield, as registered. Shown on /company and in the
 * footer, and described once in the site-wide JSON-LD (layout.tsx) as
 * LAB_ID, which articles reference as their author.
 */
export const COMPANY = {
  name: "Aavish AI Lab",
  legalName: "Aavish AI Lab LLP",
  url: "https://aavishailab.com",
  foundingDate: "2023",
  city: "Ahmedabad",
  region: "Gujarat",
  country: "India",
  countryCode: "IN",
  phone: "+91 92134 64461",
  phoneHref: "tel:+919213464461",
  email: "info@aavishield.com",
} as const;

export const LAB_ID = `${SITE_URL}/#aavish-ai-lab`;

/** The byline on guides, posts and /learn pages. */
export const AUTHOR_NAME = "Aavish AI Lab team";

/** Article author: the company behind Aavishield (see LAB_ID). */
export const authorLd = { "@type": "Organization", "@id": LAB_ID, name: COMPANY.name, url: COMPANY.url } as const;
