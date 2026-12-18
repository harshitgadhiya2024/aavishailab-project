import { SetupPanel } from "@/components/panels/screens";
import { FlowSteps } from "@/components/flow-steps";
import type { Metadata } from "next";
import { CheckCircle } from "@phosphor-icons/react/dist/ssr";
import { PixelPanel, UiCard } from "@/components/landing/visuals";
import { moduleGalleryPanel, moduleShowcase } from "@/components/panels";
import { ScreenShowcase } from "@/components/screen-showcase";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ArrowLeft, ArrowRight, ArrowUpRight } from "@phosphor-icons/react/dist/ssr";
import { Button } from "@/components/button";
import { CtaBand } from "@/components/cta-band";
import { EventPanel } from "@/components/event-panel";
import { Faq } from "@/components/faq";
import { ModuleIcon } from "@/components/icons";
import { Reveal, Stagger, StaggerItem, WordRise } from "@/components/motion/reveal";
import { Breadcrumbs, FeatureSplit, LinkCards } from "@/components/blocks";
import { ModuleVisual } from "@/components/landing/hero-widgets";
import { PageHero } from "@/components/page-hero";
import { Section, SectionHead } from "@/components/section";
import { SolutionIcon } from "@/components/solution-icon";
import { moduleShots } from "@/lib/module-shots";
import { shots } from "@/lib/shots";
import { solutionsList } from "@/lib/solutions";
import { CTA, getModule, moduleExtras, modules, type ModuleSlug, trialHref } from "@/lib/content";
import { breadcrumbLd, faqLd, JsonLd, share, SITE_URL } from "@/lib/seo";

export function generateStaticParams() {
  return modules.map((m) => ({ slug: m.slug }));
}

export const dynamicParams = false;

/** Guides and explainers about each control, linked under its FAQ. */
// Literal class names so Tailwind generates them.
const READING_COLS: Record<number, string> = { 1: "md:grid-cols-1", 2: "md:grid-cols-2", 3: "md:grid-cols-3" };
const READING_SPAN: Record<number, string> = { 2: "md:col-span-2", 3: "md:col-span-3" };

const READING: Record<ModuleSlug, { href: string; title: string; kind: string }[]> = {
  "web-gateway": [
    { href: "/knowledge-hub/web-filtering", title: "Block websites by category or domain", kind: "Guide" },
    { href: "/learn/what-is-a-secure-web-gateway", title: "What is a secure web gateway?", kind: "Explainer" },
  ],
  "application-control": [
    { href: "/knowledge-hub/block-desktop-applications", title: "Block a desktop application", kind: "Guide" },
    { href: "/learn/what-is-shadow-it", title: "What is shadow IT?", kind: "Explainer" },
  ],
  "vpn-control": [
    { href: "/knowledge-hub/vpn-and-proxy-blocking", title: "How personal VPN and proxy blocking works", kind: "Guide" },
    { href: "/learn/how-to-block-personal-vpns-on-work-laptops", title: "How do you block personal VPNs on work laptops?", kind: "Explainer" },
    { href: "/blog/personal-vpns-bypass-web-filtering", title: "Why personal VPNs quietly break your web filtering", kind: "Blog" },
  ],
  "malware-scanning": [{ href: "/knowledge-hub/malware-scanning", title: "How downloads are scanned for malware", kind: "Guide" }],
  "device-posture": [
    { href: "/knowledge-hub/device-posture", title: "Device posture checks", kind: "Guide" },
    { href: "/learn/what-is-device-posture", title: "What is device posture?", kind: "Explainer" },
    { href: "/learn/check-disk-encryption-and-firewall-on-company-laptops", title: "How do you check disk encryption and the firewall on every company laptop?", kind: "Explainer" },
  ],
  "activity-monitoring": [
    { href: "/knowledge-hub/activity-monitoring", title: "Activity monitoring and screenshots", kind: "Guide" },
    { href: "/knowledge-hub/telling-employees", title: "Telling employees about Aavishield", kind: "Guide" },
    { href: "/learn/monitor-employee-laptops-legally-in-india", title: "How do you monitor employee laptops legally in India?", kind: "Explainer" },
  ],
};

export async function generateMetadata(props: PageProps<"/platform/[slug]">): Promise<Metadata> {
  const m = getModule((await props.params).slug);
  if (!m) return {};
  const x = moduleExtras[m.slug];
  const path = `/platform/${m.slug}`;
  return {
    title: x.seoTitle,
    description: x.description,
    keywords: x.keywords,
    alternates: { canonical: path },
    ...share({ url: path, title: `${x.seoTitle} | Aavishield`, description: x.description, image: `${path}/opengraph-image` }),
  };
}

export default async function ModulePage(props: PageProps<"/platform/[slug]">) {
  const m = getModule((await props.params).slug);
  if (!m) notFound();
  const x = moduleExtras[m.slug as ModuleSlug];
  const idx = modules.indexOf(m);
  const prev = modules[(idx - 1 + modules.length) % modules.length];
  const next = modules[(idx + 1) % modules.length];
  const related = [modules[(idx + 1) % modules.length], modules[(idx + 2) % modules.length]];
  const path = `/platform/${m.slug}`;
  const ms = moduleShots[m.slug as ModuleSlug];
  const sols = solutionsList.filter((x) => x.modules.includes(m.slug as ModuleSlug)).slice(0, 3);

  return (
    <>
      <JsonLd data={breadcrumbLd([{ name: "Home", path: "" }, { name: "Platform", path: "/platform" }, { name: m.name, path }])} />
      <JsonLd data={faqLd(x.faqs)} />
      <JsonLd
        data={{
          "@context": "https://schema.org",
          "@type": "WebPage",
          name: x.seoTitle,
          description: x.description,
          url: `${SITE_URL}${path}`,
          primaryImageOfPage: `${SITE_URL}${shots[ms.hero].src}`,
          // The module is part of the one product defined on the home page.
          about: { "@id": `${SITE_URL}/#software` },
          isPartOf: { "@id": `${SITE_URL}/#website` },
        }}
      />

      {/* Header */}
      <PageHero
        top={<Breadcrumbs trail={[{ name: "Home", href: "/" }, { name: "Platform", href: "/platform" }, { name: m.name }]} />}
        eyebrow={x.seoTitle}
        title={m.headline}
        accent={[m.headline.split(" ").at(-1)!]}
        body={m.intro}
        visual={<ModuleVisual slug={m.slug as ModuleSlug} />}
      >
        <Button href={trialHref()} size="lg">{CTA.trial}</Button>
        <Button href="#faq" size="lg" variant="ghost">Read FAQs</Button>
      </PageHero>

      {/* The console, as this control's overview panel */}
      <section className="grid-band px-5 py-16 sm:px-8 md:px-12 md:py-24">
        <ScreenShowcase shot={shots[ms.hero]} panel={moduleShowcase(m.slug as ModuleSlug)} />
      </section>


      {/* Capabilities */}
      <section className="grid-band px-5 py-16 sm:px-8 md:px-12 md:py-24">
        <h2 className="mb-12 max-w-2xl text-4xl font-normal leading-[1.05] tracking-tight md:text-5xl">
          <WordRise text={`What ${m.name} does.`} accent={["does."]} />
        </h2>
        <Stagger className="grid gap-px overflow-hidden rounded-[6px] border border-line bg-line sm:grid-cols-2">
          {m.capabilities.map((c) => (
            <StaggerItem key={c.title} className="group bg-bg p-8 transition-colors duration-300 hover:bg-surface md:p-10">
              <span className="mb-6 block h-0.5 w-8 bg-brand transition-[width] duration-500 ease-out-expo group-hover:w-16" />
              <h3 className="text-xl font-normal tracking-tight text-fg">{c.title}</h3>
              <p className="mt-3 max-w-[44ch] leading-relaxed text-muted">{c.body}</p>
            </StaggerItem>
          ))}
        </Stagger>
      </section>

      {/* Gallery: the console, screen by screen */}
      <Section>
        <SectionHead eyebrow="In the console" title={`${m.name}, screen by screen.`} accent={["screen"]} body="The screens you will use most, with demo data." />
        <div className="mt-16 grid gap-24">
          {ms.gallery.map((g, i) => (
            <FeatureSplit key={g.title} eyebrow={`0${i + 1}`} title={g.title} body={g.body} points={g.points} shot={shots[g.shot]} visual={moduleGalleryPanel(m.slug as ModuleSlug, i)} crop={g.crop} reverse={i % 2 === 1} />
          ))}
        </div>
      </Section>

      {/* At a glance: example events, coverage and the decision path, as landing-page widgets */}
      <Section>
        <SectionHead eyebrow="At a glance" title={`${m.name}, in three cards.`} accent={["three"]} />
        <div className="mt-12 grid grid-cols-1 gap-px overflow-hidden rounded-[4px] border border-line bg-line lg:grid-cols-3">
          <div className="flex flex-col bg-bg">
            <PixelPanel className="grid h-[360px] place-items-center rounded-none border-0 border-b border-line p-6">
              <EventPanel title={m.name} events={m.events} className="w-full max-w-[340px]" />
            </PixelPanel>
            <p className="px-6 py-5 text-sm leading-relaxed text-muted">What a day of {m.name.toLowerCase()} decisions looks like in the console.</p>
          </div>
          <div className="flex flex-col bg-bg">
            <PixelPanel className="grid h-[360px] place-items-center rounded-none border-0 border-b border-line p-6">
              <UiCard title="What it covers" className="w-full max-w-[340px]">
                <ul className="grid gap-2.5">
                  {m.capabilities.map((c) => (
                    <li key={c.title} className="flex items-center gap-2.5 text-[13px] text-fg">
                      <CheckCircle size={15} weight="fill" className="shrink-0 text-brand" />
                      {c.title}
                    </li>
                  ))}
                </ul>
              </UiCard>
            </PixelPanel>
            <p className="px-6 py-5 text-sm leading-relaxed text-muted">{m.short}</p>
          </div>
          <div className="flex flex-col bg-bg">
            <PixelPanel className="grid h-[360px] place-items-center rounded-none border-0 border-b border-line p-6">
              <UiCard title="How it decides" className="w-full max-w-[340px]">
                <ol className="relative grid gap-4">
                  <span aria-hidden className="absolute bottom-3 left-[11px] top-3 w-px bg-line" />
                  {m.flow.map((f, i) => (
                    <li key={f.verb} className="relative flex gap-3">
                      <span className="grid size-6 shrink-0 place-items-center rounded-[4px] bg-brand font-mono text-[11px] text-on-brand">{i + 1}</span>
                      <span className="min-w-0">
                        <span className="block text-[13px] text-fg">{f.verb}</span>
                        <span className="mt-0.5 block text-[11.5px] leading-snug text-muted">{f.body}</span>
                      </span>
                    </li>
                  ))}
                </ol>
              </UiCard>
            </PixelPanel>
            <p className="px-6 py-5 text-sm leading-relaxed text-muted">Every decision happens on the device, against signed policy.</p>
          </div>
        </div>
      </Section>


      {/* Flow */}
      <section className="grid-band">
        <FlowSteps slug={m.slug as ModuleSlug} name={m.name} steps={m.flow} />
      </section>

      {/* Setup */}
      <Section>
        <div className="grid items-center gap-12 lg:grid-cols-[0.85fr_1.15fr] lg:gap-14">
          <div>
            <SectionHead eyebrow="Setup" title="Switched on in minutes." accent={["minutes."]} body={`${m.name} runs in the same agent and console as every other control. Turning it on is a few choices in a policy.`} />
            <div className="mt-8 grid gap-3">
              {["No appliance to install", "No network or VPN change", "No separate agent on the device"].map((x, i) => (
                <Reveal key={x} delay={0.1 + i * 0.06} className="flex items-center gap-3 text-[15px] text-fg-2">
                  <CheckCircle size={18} weight="fill" className="shrink-0 text-brand" />
                  {x}
                </Reveal>
              ))}
            </div>
          </div>
          <Reveal y={40} className="min-w-0">
            <PixelPanel className="grid place-items-center p-4 sm:p-8 lg:h-[600px] lg:p-10">
              <div className="w-full max-w-[560px]">
                <SetupPanel name={m.name} steps={ms.setup} />
              </div>
            </PixelPanel>
          </Reveal>
        </div>
      </Section>

      {/* Use cases */}
      <section className="grid-band px-5 py-16 sm:px-8 md:px-12 md:py-24">
        <h2 className="max-w-2xl text-4xl font-normal leading-[1.05] tracking-tight md:text-5xl">
          <WordRise text="Where teams use it." accent={["use"]} />
        </h2>
        <div className="mt-14 grid gap-12 md:grid-cols-3 md:gap-8">
          {x.useCases.map((u, i) => (
            <Reveal key={u.title} delay={i * 0.1} className={i === 1 ? "md:mt-12" : i === 2 ? "md:mt-24" : ""}>
              <div className="border-t-2 border-brand pt-6">
                <h3 className="text-xl font-normal tracking-tight text-fg">{u.title}</h3>
                <p className="mt-3 leading-relaxed text-muted">{u.body}</p>
              </div>
            </Reveal>
          ))}
        </div>
      </section>

      {/* Problems this solves */}
      {sols.length > 0 && (
        <Section>
          <SectionHead eyebrow="Problems it solves" title={`Where ${m.name} makes the difference.`} />
          <div className="mt-12">
            <LinkCards items={sols.map((x2) => ({ href: `/solutions/${x2.slug}`, title: x2.name, body: x2.menu, icon: <SolutionIcon icon={x2.icon} size={22} /> }))} more={{ href: "/solutions", label: "All solutions" }} />
          </div>
        </Section>
      )}

      {/* FAQ */}
      <section id="faq" className="grid-band grid scroll-mt-24 gap-10 px-5 py-16 sm:px-8 md:grid-cols-[0.8fr_1.2fr] md:px-12 md:py-24">
        <h2 className="text-4xl font-normal leading-[1.05] tracking-tight md:text-5xl">
          {m.name} questions
        </h2>
        <Reveal delay={0.1}>
          <Faq items={x.faqs} />
        </Reveal>
      </section>

      {/* Further reading: the guides and explainers about this control */}
      {READING[m.slug].length > 0 && (
        <section aria-labelledby="reading" className="grid-band px-5 py-16 sm:px-8 md:px-12 md:py-20">
          <h2 id="reading" className="text-2xl font-normal tracking-tight text-fg">Read more about {m.name}</h2>
          {/* As many columns as links (up to 3), and the last card stretches
              across a part-filled row, so no empty grey cell shows. */}
          <ul className={`mt-8 grid grid-cols-1 gap-px overflow-hidden rounded-[6px] border border-line bg-line ${READING_COLS[Math.min(READING[m.slug].length, 3)]}`}>
            {READING[m.slug].map((r, i, all) => (
              <li key={r.href} className={`bg-bg ${i === all.length - 1 && all.length > 3 ? READING_SPAN[3 - ((all.length - 1) % 3)] ?? "" : ""}`}>
                <Link href={r.href} className="group flex h-full flex-col p-6 transition-shadow duration-300 hover:shadow-[inset_0_0_0_1px_rgb(255_112_0/0.45)]">
                  <span className="font-mono text-[11px] uppercase tracking-[0.1em] text-muted">{r.kind}</span>
                  <span className="mt-3 text-[1.05rem] leading-snug tracking-[-0.015em] text-fg">{r.title}</span>
                  <span className="mt-5 inline-flex items-center gap-1.5 font-mono text-[11px] uppercase tracking-[0.1em] text-fg group-hover:text-brand-ink">
                    Read <ArrowUpRight size={12} />
                  </span>
                </Link>
              </li>
            ))}
          </ul>
        </section>
      )}

      {/* Related */}
      <section className="grid-band px-5 py-16 sm:px-8 md:px-12 md:py-24">
        <h2 className="text-2xl font-normal tracking-tight text-fg">Works well with</h2>
        <div className="mt-8 grid grid-cols-1 gap-4 md:grid-cols-2 [&>*]:min-w-0">
          {related.map((r) => (
            <Link key={r.slug} href={`/platform/${r.slug}`} className="group flex items-center gap-5 rounded-[6px] border border-line p-6 transition-colors duration-300 hover:border-brand/40">
              <span className="grid size-12 shrink-0 place-items-center rounded-[4px] border border-line text-fg transition-colors duration-300 group-hover:border-brand group-hover:bg-brand group-hover:text-on-brand">
                <ModuleIcon icon={r.icon} size={22} />
              </span>
              <span className="min-w-0 flex-1">
                <span className="block font-medium text-fg">{r.name}</span>
                <span className="mt-1 block truncate text-sm text-muted">{r.short}</span>
              </span>
              <ArrowUpRight size={18} className="shrink-0 text-muted transition-[transform,color] duration-300 ease-out-expo group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-brand-ink" />
            </Link>
          ))}
        </div>

        <nav aria-label="Other features" className="mt-10 flex items-center justify-between gap-4 border-t border-line pt-8 text-sm">
          <Link href={`/platform/${prev.slug}`} className="group flex min-w-0 items-center gap-2 text-muted hover:text-fg">
            <ArrowLeft size={14} weight="bold" className="shrink-0 transition-transform group-hover:-translate-x-1" />
            <span className="truncate">{prev.name}</span>
          </Link>
          <Link href={`/platform/${next.slug}`} className="group flex min-w-0 items-center gap-2 text-right text-muted hover:text-fg">
            <span className="truncate">{next.name}</span>
            <ArrowRight size={14} weight="bold" className="shrink-0 transition-transform group-hover:translate-x-1" />
          </Link>
        </nav>
      </section>

      <CtaBand />
    </>
  );
}
