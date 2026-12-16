import { ArtBand } from "@/components/flow-steps";
import type { Metadata } from "next";
import { ModuleVisual } from "@/components/landing/hero-widgets";
import { PageHero } from "@/components/page-hero";
import { notFound } from "next/navigation";
import { Breadcrumbs, CardGrid, FaqSection, FeatureSplit, LinkCards } from "@/components/blocks";
import { Button } from "@/components/button";
import { CtaBand } from "@/components/cta-band";
import { ModuleIcon } from "@/components/icons";
import { Section, SectionHead } from "@/components/section";
import { SolutionIcon } from "@/components/solution-icon";
import { CTA, getModule, type ModuleSlug, trialHref } from "@/lib/content";
import { breadcrumbLd, faqLd, JsonLd, share } from "@/lib/seo";
import { shots } from "@/lib/shots";
import { getIndustry, getSolution, industries } from "@/lib/solutions";

export function generateStaticParams() {
  return industries.map((i) => ({ slug: i.slug }));
}

export const dynamicParams = false;

export async function generateMetadata(props: PageProps<"/industries/[slug]">): Promise<Metadata> {
  const ind = getIndustry((await props.params).slug);
  if (!ind) return {};
  const path = `/industries/${ind.slug}`;
  return {
    title: ind.seoTitle,
    description: ind.description,
    alternates: { canonical: path },
    ...share({ url: path, title: `${ind.seoTitle} | Aavishield`, description: ind.description, image: `${path}/opengraph-image` }),
  };
}

const rollout = [
  { title: "Week 1: pilot", body: "Enroll a handful of devices, switch on the web categories you care about and review device posture." },
  { title: "Week 2: review", body: "Look at real events with your team and decide what to block, allow or watch." },
  { title: "Week 3: roll out", body: "Send the enrollment link to everyone. Policy applies the moment each device enrolls." },
  { title: "Ongoing: report", body: "Use the executive summary and compliance reports for leadership, clients and auditors." },
];

// Line art for each rollout stage: choosing pilot devices, reviewing events,
// devices enrolling, and reports measured against the baseline.
const ROLLOUT_ART: { slug: ModuleSlug; kind: number }[] = [
  { slug: "activity-monitoring", kind: 0 },
  { slug: "web-gateway", kind: 2 },
  { slug: "application-control", kind: 0 },
  { slug: "device-posture", kind: 1 },
];

export default async function IndustryPage(props: PageProps<"/industries/[slug]">) {
  const ind = getIndustry((await props.params).slug);
  if (!ind) notFound();
  const path = `/industries/${ind.slug}`;
  const others = industries.filter((i) => i.slug !== ind.slug);

  return (
    <>
      <JsonLd data={breadcrumbLd([{ name: "Home", path: "" }, { name: "Industries", path: "/industries" }, { name: ind.name, path }])} />
      <JsonLd data={faqLd(ind.faqs)} />

      {/* 1. Hero */}
      <PageHero
        top={<Breadcrumbs trail={[{ name: "Home", href: "/" }, { name: "Industries", href: "/industries" }, { name: ind.name }]} />}
        eyebrow={ind.seoTitle}
        title={ind.headline}
        accent={ind.accent}
        body={ind.intro}
        visual={<ModuleVisual slug={ind.modules[0]} />}
      >
        <Button href={trialHref()} size="lg">{CTA.trial}</Button>
        <Button href="#use-cases" size="lg" variant="ghost">Use cases</Button>
      </PageHero>

      {/* 2. Challenges */}

      <Section>
        <SectionHead eyebrow="Challenges" title={`What makes security hard in ${ind.name.toLowerCase()}.`} />
        <div className="mt-12"><CardGrid items={ind.challenges} cols={4} /></div>
      </Section>

      {/* 3. Use cases */}
      <Section id="use-cases">
        <SectionHead eyebrow="Use cases" title="How teams like yours use Aavishield." accent={["yours"]} />
        <div className="mt-16 grid gap-24">
          {ind.useCases.map((u, i) => (
            <FeatureSplit key={u.title} eyebrow={`Use case ${i + 1}`} title={u.title} body={u.body} shot={shots[u.shot]} reverse={i % 2 === 1} />
          ))}
        </div>
      </Section>

      {/* 4. Controls */}
      <Section>
        <SectionHead eyebrow="Controls" title="The controls that matter most here." />
        <div className="mt-12">
          <LinkCards items={ind.modules.map((slug) => { const m = getModule(slug)!; return { href: `/platform/${m.slug}`, title: m.name, body: m.short, icon: <ModuleIcon icon={m.icon} size={22} /> }; })} more={{ href: "/platform", label: "All six controls" }} />
        </div>
      </Section>

      {/* 5. Rollout */}
      <section className="grid-band">
        <ArtBand
          label="Rollout"
          title="From pilot to every device in"
          accent="three weeks."
          items={rollout.map((r, i) => ({ title: r.title, body: r.body, art: ROLLOUT_ART[i] }))}
        />
      </section>

      {/* 6. Related problems */}
      <Section>
        <SectionHead eyebrow="Related problems" title="Problems we solve in this industry." />
        <div className="mt-12">
          <LinkCards items={ind.solutions.map((sl) => { const s = getSolution(sl)!; return { href: `/solutions/${s.slug}`, title: s.name, body: s.menu, icon: <SolutionIcon icon={s.icon} size={22} /> }; })} more={{ href: "/solutions", label: "All solutions" }} />
        </div>
      </Section>

      {/* 7. FAQ */}
      <FaqSection title={`${ind.name}: questions`} items={ind.faqs} />

      {/* 8. Other industries */}
      <Section>
        <h2 className="text-2xl font-normal tracking-tight text-fg">Other industries</h2>
        <div className="mt-8">
          <LinkCards items={others.map((o) => ({ href: `/industries/${o.slug}`, title: o.name, body: o.menu, icon: <SolutionIcon icon={o.icon} size={22} /> }))} more={{ href: "/industries", label: "All industries" }} />
        </div>
      </Section>

      <CtaBand title={`See Aavishield for ${ind.name.toLowerCase()}.`} />
    </>
  );
}
