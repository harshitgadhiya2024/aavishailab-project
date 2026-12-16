import { getLearnPage, learnPages } from "@/lib/learn";
import { ogCard, ogSize } from "@/lib/og";

export const alt = "Aavishield Learn: plain answers about endpoint security";
export const size = ogSize;
export const contentType = "image/png";

export function generateStaticParams() {
  return learnPages.map((p) => ({ slug: p.slug }));
}

export default async function Image({ params }: { params: Promise<{ slug: string }> }) {
  const p = getLearnPage((await params).slug)!;
  return ogCard({ eyebrow: "Aavishield Learn", title: p.title });
}
