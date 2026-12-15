import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  output: "standalone",
  poweredByHeader: false,
  compress: true,
  // Link otherwise attaches onTouchStart only on the client, which React 19
  // reports as a hydration mismatch on every <Link>.
  experimental: { linkNoTouchStart: true },
  images: {
    formats: ["image/avif", "image/webp"],
    // Up to the screenshots' own 2880px width, so console captures stay sharp on
    // high-density screens.
    deviceSizes: [390, 640, 828, 1080, 1280, 1600, 1920, 2560, 2880],
    // 90 is used for console screenshots, where small UI text must stay crisp.
    qualities: [75, 90],
    imageSizes: [96, 160, 256, 320, 480],
    minimumCacheTTL: 60 * 60 * 24 * 30,
  },
  // Pages that were removed with the product features they described. 308s
  // send old links and search results to the closest page that still exists.
  async redirects() {
    return [
      { source: "/platform/data-loss-prevention", destination: "/platform", permanent: true },
      { source: "/solutions/ai-data-leakage", destination: "/platform/web-gateway", permanent: true },
      { source: "/knowledge-hub/how-dlp-works", destination: "/knowledge-hub/what-is-aavishield", permanent: true },
      { source: "/knowledge-hub/what-dlp-detects", destination: "/knowledge-hub/what-is-aavishield", permanent: true },
      { source: "/blog/what-your-team-pastes-into-ai-tools", destination: "/blog", permanent: true },
    ];
  },
  // Markdown copies of articles for AI tools (src/app/md/[kind]/[slug]).
  async rewrites() {
    return [
      { source: "/knowledge-hub/:slug.md", destination: "/md/guide/:slug" },
      { source: "/blog/:slug.md", destination: "/md/blog/:slug" },
      { source: "/learn/:slug.md", destination: "/md/learn/:slug" },
    ];
  },
  async headers() {
    return [
      {
        source: "/brand/:path*",
        headers: [{ key: "Cache-Control", value: "public, max-age=604800, stale-while-revalidate=86400" }],
      },
      {
        source: "/images/:path*",
        headers: [{ key: "Cache-Control", value: "public, max-age=604800, stale-while-revalidate=86400" }],
      },
      {
        source: "/:path*",
        headers: [
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
          { key: "X-Frame-Options", value: "SAMEORIGIN" },
          { key: "Strict-Transport-Security", value: "max-age=63072000; includeSubDomains; preload" },
          { key: "Content-Security-Policy", value: "frame-ancestors 'self'" },
          { key: "Permissions-Policy", value: "camera=(), microphone=(), geolocation=(), interest-cohort=()" },
        ],
      },
    ];
  },
};

export default nextConfig;
