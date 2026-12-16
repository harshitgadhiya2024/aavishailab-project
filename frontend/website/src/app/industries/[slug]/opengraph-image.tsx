import { ogCard, ogSize } from "@/lib/og";
import { getIndustry, industries } from "@/lib/solutions";

export const alt = "Aavishield by industry";
export const size = ogSize;
export const contentType = "image/png";

export function generateStaticParams() {
  return industries.map((i) => ({ slug: i.slug }));
}

export default async function Image({ params }: { params: Promise<{ slug: string }> }) {
  const i = getIndustry((await params).slug)!;
  return ogCard({ eyebrow: `Aavishield for ${i.name}`, title: i.headline });
}
