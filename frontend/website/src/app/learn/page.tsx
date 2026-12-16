import type { Metadata } from "next";
import { Button } from "@/components/button";
import { LinkCards } from "@/components/blocks";
import { CtaBand } from "@/components/cta-band";
import { FaqHero } from "@/components/landing/hero-widgets";
import { PageHero } from "@/components/page-hero";
import { Section, SectionHead } from "@/components/section";
import { learnPages } from "@/lib/learn";
import { breadcrumbLd, FEED_ALTERNATE, JsonLd, share, SITE_URL } from "@/lib/seo";

const description =
  "Plain answers to common endpoint security questions: what endpoint security is, shadow IT, secure web gateways, MDM, and how to block personal VPNs.";

export const metadata: Metadata = {
  title: "Learn Endpoint Security: Plain Answers",
  description,
  alternates: { canonical: "/learn", types: FEED_ALTERNATE },
  ...share({ url: "/learn", title: "Learn Endpoint Security: Plain Answers | Aavishield", description }),
};

export default function LearnIndex() {
  return (
    <>
      <JsonLd data={breadcrumbLd([{ name: "Home", path: "" }, { name: "Learn", path: "/learn" }])} />
      <JsonLd
        data={{
          "@context": "https://schema.org",
          "@type": "CollectionPage",
          name: "Learn endpoint security",
          description,
          url: `${SITE_URL}/learn`,
          isPartOf: { "@id": `${SITE_URL}/#website` },
          hasPart: learnPages.map((p) => ({ "@type": "Article", headline: p.title, url: `${SITE_URL}/learn/${p.slug}` })),
        }}
      />

      <PageHero
        eyebrow="Learn"
        title="Endpoint security, in plain words."
        accent={["plain"]}
        body="Short, direct answers to the questions teams ask before they choose a tool. Each page starts with the answer, then explains the details."
        visual={<FaqHero />}
      >
        <Button href="/knowledge-hub" size="lg" variant="ghost">Product guides</Button>
      </PageHero>

      <Section>
        <SectionHead eyebrow="Explainers" title="Start with the question you have." accent={["question"]} />
        <div className="mt-10">
          <LinkCards items={learnPages.map((p) => ({ href: `/learn/${p.slug}`, title: p.title, body: p.short }))} />
        </div>
      </Section>

      <CtaBand />
    </>
  );
}
