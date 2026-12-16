import type { Metadata } from "next";
import { DocPage, FeatureTable } from "@/components/DocPage";

export const metadata: Metadata = {
  title: "Application Control",
  description: "Controlling the software that runs on company laptops, including VPN and proxy apps, not just websites.",
  alternates: { canonical: "/company/app-cloud-control" },
  openGraph: { title: "Application Control | Aavishield Docs", description: "Controlling the software that runs on company laptops, including VPN and proxy apps, not just websites.", url: "/company/app-cloud-control" },
};

export default function Page() {
  return (
    <DocPage
      path="/company/app-cloud-control"
      title="Application Control"
      description="Controlling the software that runs on company laptops, including VPN and proxy apps, not just websites."
      audience="Company"
    >
      <h2>Application Control</h2>
      <p>
        This covers software running on the device itself, not just what&apos;s browsed to. The
        Application Control page has a catalog of known applications plus your own rules to allow or
        block specific software by process — and an events feed showing every time a launch was
        blocked, so you can see what&apos;s actually being attempted.
      </p>
      <p>
        VPN and proxy apps are in the catalog too. Blocking them stops employees from getting around
        your web filtering, and every attempt shows up in the Application control report.
      </p>

      <h2>What each is for</h2>
      <FeatureTable
        rows={[
          { name: "Web Gateway", desc: "\"Can this website be reached at all?\"" },
          { name: "Application Control", desc: "\"Can this software run on the device?\"" },
        ]}
      />
    </DocPage>
  );
}
