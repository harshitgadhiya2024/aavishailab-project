import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ArrowUpRight } from "@phosphor-icons/react/dist/ssr";
import { Breadcrumbs, FaqSection, LinkCards } from "@/components/blocks";
import { Prose } from "@/components/cms/prose";
import { CtaBand } from "@/components/cta-band";
import { Label } from "@/components/landing/grid";
import { Section, SectionHead } from "@/components/section";
import { formatDate } from "@/lib/cms";
import { CTA, trialHref } from "@/lib/content";
import { getLearnPage, learnPages } from "@/lib/learn";
import { outline, parseMarkdown } from "@/lib/markdown";
import { AUTHOR_NAME, authorLd, breadcrumbLd, faqLd, JsonLd, share, SITE_URL } from "@/lib/seo";

export function generateStaticParams() {
  return learnPages.map((p) => ({ slug: p.slug }));
}

export const dynamicParams = false;

export async function generateMetadata(props: PageProps<"/learn/[slug]">): Promise<Metadata> {
  const p = getLearnPage((await props.params).slug);
  if (!p) return {};
  const path = `/learn/${p.slug}`;
  return {
    title: p.seoTitle,
    description: p.description,
    keywords: p.keywords,
    alternates: { canonical: path },
    ...share({ url: path, type: "article", title: `${p.seoTitle} | Aavishield`, description: p.description, image: `${path}/opengraph-image`, publishedTime: p.published, modifiedTime: p.updated }),
  };
}

export default async function LearnPage(props: PageProps<"/learn/[slug]">) {
  const p = getLearnPage((await props.params).slug);
  if (!p) notFound();
  const path = `/learn/${p.slug}`;
  const blocks = parseMarkdown(p.body);
  const toc = outline(blocks);
  // The three explainers after this one, wrapping around the list. Taking the
  // first three for every page meant only those three were ever linked and
  // each new explainer got no links from the others.
  const at = learnPages.findIndex((o) => o.slug === p.slug);
  const others = [1, 2, 3].map((k) => learnPages[(at + k) % learnPages.length]).filter((o) => o.slug !== p.slug);
  const updated = p.updated !== p.published ? p.updated : null;

  return (
    <>
      <JsonLd data={breadcrumbLd([{ name: "Home", path: "" }, { name: "Learn", path: "/learn" }, { name: p.title, path }])} />
      <JsonLd data={faqLd(p.faqs)} />
      <JsonLd
        data={{
          "@context": "https://schema.org",
          "@type": "Article",
          headline: p.title,
          description: p.description,
          abstract: p.answer,
          url: `${SITE_URL}${path}`,
          mainEntityOfPage: `${SITE_URL}${path}`,
          datePublished: p.published,
          dateModified: p.updated,
          keywords: p.keywords.join(", "),
          author: authorLd,
          isPartOf: { "@id": `${SITE_URL}/#website` },
          publisher: { "@id": `${SITE_URL}/#org` },
          image: `${SITE_URL}/opengraph-image`,
        }}
      />

      {/* Header: the question, then the short answer, so the page answers it in the first lines. */}
      <header className="grid-band px-5 pb-12 pt-10 sm:px-8 md:px-12 md:pb-16 md:pt-14">
        <Breadcrumbs trail={[{ name: "Home", href: "/" }, { name: "Learn", href: "/learn" }, { name: p.title }]} />
        <div className="mt-10">
          <Label>Learn</Label>
          <h1 className="mt-6 max-w-[24ch] text-[2.3rem] font-normal leading-[1.05] tracking-[-0.035em] text-fg sm:text-[3rem] lg:text-[3.4rem]">{p.title}</h1>
          <div className="mt-8 max-w-[68ch] rounded-[6px] border border-brand/25 bg-brand-soft px-5 py-4">
            <p className="font-mono text-[11px] uppercase tracking-[0.1em] text-brand-ink">Short answer</p>
            <p className="mt-2 text-[17px] leading-relaxed text-fg">{p.answer}</p>
          </div>
          <p className="mt-8 flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-[11px] uppercase tracking-[0.08em] text-muted">
            <a href="/company#author" rel="author" className="text-fg hover:text-brand-ink">{AUTHOR_NAME}</a>
            <span aria-hidden>·</span>
            <time dateTime={p.published}>{formatDate(p.published)}</time>
            {updated && <><span aria-hidden>·</span><span>Updated <time dateTime={updated}>{formatDate(updated)}</time></span></>}
          </p>
        </div>
      </header>

      {/* Article */}
      <div className="grid-band px-5 py-12 sm:px-8 md:px-12 md:py-16">
        <div className="grid grid-cols-1 gap-12 lg:grid-cols-[1fr_220px] [&>*]:min-w-0">
          <article>
            <Prose blocks={blocks} />
          </article>
          {toc.length > 1 && (
            <aside className="hidden lg:block">
              <div className="sticky top-28">
                <p className="font-mono text-[11px] uppercase tracking-[0.1em] text-muted">On this page</p>
                <ul className="mt-4 grid gap-2">
                  {toc.map((h) => (
                    <li key={h.id}>
                      <a href={`#${h.id}`} className="text-[13.5px] leading-snug text-muted transition-colors hover:text-brand-ink">{h.text.replace(/[*`_]/g, "")}</a>
                    </li>
                  ))}
                </ul>
                <div className="mt-8 rounded-[6px] border border-brand/20 bg-brand-soft p-4">
                  <p className="text-sm text-fg">See it on your own devices.</p>
                  <a href={trialHref()} className="mt-3 inline-flex items-center gap-1.5 font-mono text-[11px] uppercase tracking-[0.1em] text-brand-ink hover:underline">
                    {CTA.trial} <ArrowUpRight size={12} />
                  </a>
                </div>
              </div>
            </aside>
          )}
        </div>
      </div>

      <FaqSection title="Common questions" items={p.faqs} />

      <Section>
        <SectionHead eyebrow="Where Aavishield fits" title="Read next." />
        <div className="mt-10">
          <LinkCards items={p.next} />
        </div>
      </Section>

      <section className="grid-band px-5 py-16 sm:px-8 md:px-12 md:py-20">
        <Label>More explainers</Label>
        <div className="mt-8 grid grid-cols-1 gap-px overflow-hidden rounded-[6px] border border-line bg-line md:grid-cols-3">
          {others.map((o) => (
            <Link key={o.slug} href={`/learn/${o.slug}`} className="group flex flex-col bg-bg p-6 transition-shadow duration-300 hover:shadow-[inset_0_0_0_1px_rgb(255_112_0/0.45)]">
              <span className="text-[1.1rem] leading-snug tracking-[-0.015em] text-fg">{o.title}</span>
              <span className="mt-2 line-clamp-2 text-sm text-muted">{o.short}</span>
              <span className="mt-5 inline-flex items-center gap-1.5 font-mono text-[11px] uppercase tracking-[0.1em] text-fg group-hover:text-brand-ink">
                Read <ArrowUpRight size={12} />
              </span>
            </Link>
          ))}
        </div>
      </section>

      <CtaBand />
    </>
  );
}
