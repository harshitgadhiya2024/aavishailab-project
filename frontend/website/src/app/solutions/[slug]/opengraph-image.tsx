import { ogCard, ogSize } from "@/lib/og";
import { getSolution, solutionsList } from "@/lib/solutions";

export const alt = "Aavishield solution";
export const size = ogSize;
export const contentType = "image/png";

export function generateStaticParams() {
  return solutionsList.map((s) => ({ slug: s.slug }));
}

export default async function Image({ params }: { params: Promise<{ slug: string }> }) {
  const s = getSolution((await params).slug)!;
  return ogCard({ eyebrow: `Aavishield for ${s.name.toLowerCase()}`, title: s.headline });
}
