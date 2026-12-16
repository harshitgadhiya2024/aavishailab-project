const securityHeaders = [
  { key: "X-Frame-Options", value: "DENY" },
  { key: "Content-Security-Policy", value: "frame-ancestors 'none'" },
  { key: "Strict-Transport-Security", value: "max-age=63072000; includeSubDomains; preload" },
  { key: "X-Content-Type-Options", value: "nosniff" },
  { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
  { key: "Permissions-Policy", value: "camera=(), microphone=(), geolocation=(), interest-cohort=()" },
  // The console is not for search: its sign-in and sign-up pages were being
  // indexed and quoted in Google's AI answers. A header (not robots.txt) so
  // crawlers can fetch the page and see it.
  { key: "X-Robots-Tag", value: "noindex, nofollow" },
];

/** @type {import('next').NextConfig} */
const nextConfig = {
  output: "standalone",
  env: {
    NEXT_PUBLIC_API_URL: process.env.NEXT_PUBLIC_API_URL || "http://localhost:6000",
    NEXT_PUBLIC_AI_URL: process.env.NEXT_PUBLIC_AI_URL || "http://localhost:6002",
    NEXT_PUBLIC_WS_URL: process.env.NEXT_PUBLIC_WS_URL || "ws://localhost:6000",
  },
  async headers() {
    return [{ source: "/:path*", headers: securityHeaders }];
  },
  async redirects() {
    return [
      // The root used redirect() in a static page, which Next 14 prerendered
      // as a 307 with no Location header (crawlers report a redirect error).
      { source: "/", destination: "/dashboard", permanent: false },
      // Retired page: old bookmarks land on the overview instead of a 404.
      { source: "/dashboard/dlp", destination: "/dashboard", permanent: false },
    ];
  },
};
module.exports = nextConfig;
