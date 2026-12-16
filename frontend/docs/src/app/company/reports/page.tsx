import type { Metadata } from "next";
import { DocPage, FeatureTable, Callout } from "@/components/DocPage";

export const metadata: Metadata = {
  title: "Activity & Reports",
  description: "Nine reports, from an executive summary to policy effectiveness, viewable on screen and downloadable as PDF, Excel or CSV.",
  alternates: { canonical: "/company/reports" },
  openGraph: { title: "Activity & Reports | Aavishield Docs", description: "Nine reports, from an executive summary to policy effectiveness, viewable on screen and downloadable as PDF, Excel or CSV.", url: "/company/reports" },
};

export default function Page() {
  return (
    <DocPage
      path="/company/reports"
      title="Activity & Reports"
      description="Nine reports, from an executive summary to policy effectiveness, viewable on screen and downloadable as PDF, Excel or CSV."
      audience="Company"
    >
      <p>
        Pick a report and a time window to see it as charts and a data table. You can narrow most
        reports to one employee or one control. Every report downloads as PDF (to share or print),
        Excel (summary and data sheets, all rows) or CSV.
      </p>

      <FeatureTable
        rows={[
          { name: "Executive summary", desc: "Protection status, incidents by control and change vs the previous period. The one to send to management." },
          { name: "All incidents", desc: "Every blocked or flagged event, with employee, device, control and policy. Your audit log." },
          { name: "Web filtering", desc: "Blocked websites by domain and category, and who tried to reach them." },
          { name: "Application control", desc: "Blocked applications and VPN bypass attempts, by app and by employee." },
          { name: "Employee risk", desc: "Incidents per employee, broken down by control, ranked by incident count." },
          { name: "Employee activity", desc: "Tracked and active hours, activity level and screenshots per employee." },
          { name: "Device compliance", desc: "Every device with agent status, last check-in and security settings that are turned off, plus employees with no device." },
          { name: "Policy effectiveness", desc: "Which policies fire and how often, so you can tune or retire them." },
          { name: "Access requests", desc: "Exception requests from employees and how they were decided." },
        ]}
      />

      <h2>AI briefing</h2>
      <p>
        The executive summary has an &quot;AI briefing&quot; panel that writes a short narrative and
        recommended actions from the report&apos;s own aggregate numbers.
      </p>
      <Callout type="note" title="No raw data leaves your report scope">
        The briefing only ever sends aggregate counts and chart data to generate its summary — never
        raw event rows, filenames, or employee identifiers.
      </Callout>
    </DocPage>
  );
}
