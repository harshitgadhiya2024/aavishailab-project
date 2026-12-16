import type { MetadataRoute } from "next";
import { allPages } from "@/lib/nav";

const BASE = "https://docs.aavishield.com";

// Every page in the sidebar, plus the home page.
export default function sitemap(): MetadataRoute.Sitemap {
  return [
    { url: `${BASE}/`, changeFrequency: "monthly", priority: 1 },
    ...allPages.map((p) => ({ url: `${BASE}${p.href}`, changeFrequency: "monthly" as const, priority: 0.7 })),
  ];
}
