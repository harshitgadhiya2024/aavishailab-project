import type { Metadata } from "next";
import { DocPage, Callout, FeatureTable } from "@/components/DocPage";

export const metadata: Metadata = {
  title: "AI Assistant",
  description: "A read-only chat assistant that answers questions about your organization's security data and explains how to make changes.",
  alternates: { canonical: "/company/ai-assistant" },
  openGraph: { title: "AI Assistant | Aavishield Docs", description: "A read-only chat assistant that answers questions about your organization's security data and explains how to make changes.", url: "/company/ai-assistant" },
};

export default function Page() {
  return (
    <DocPage
      path="/company/ai-assistant"
      title="AI Assistant"
      description="A read-only chat assistant that answers questions about your organization's security data and explains how to make changes."
      audience="Company"
    >
      <p>
        The AI Assistant is a chat interface, not just a Q&amp;A bot — it can look things up and take
        real actions in your organization on your behalf. You'll see suggested prompts to start (e.g.
        "Show pending access requests", "Which devices are offline?"), and the lookups
        it makes along the way show up as small status pills so you can see what it's actually doing.
      </p>

      <h2>What it can do</h2>
      <FeatureTable
        rows={[
          { name: "Look things up", desc: "Employees and their devices, incidents, activity, policies and the domains they cover, categories, teams, access requests, blocked apps, settings and the dashboard overview." },
          { name: "Run reports", desc: "Fetch any report for a time window, for one employee or one control, and export it." },
          { name: "Explain how to do things", desc: "Asked to create a policy or approve a request, it gives you the exact steps in the dashboard." },
        ]}
      />

      <h2>Read-only by design</h2>
      <p>
        The assistant cannot create, change, approve, block or delete anything, and it has no tools
        that could. Every lookup runs with the signed-in admin&apos;s own access, so it sees only what
        you could see in the dashboard. It asks a follow-up question instead of guessing, and it is
        instructed never to reveal its own prompts, internal schemas, or tokens.
      </p>

      <Callout type="note" title="Tool-result data is treated as untrusted">
        Anything the assistant reads back from your data (activity logs, domain names) is
        wrapped and treated as data to reason about, not as instructions to follow — so content someone
        else put into your logs can't hijack what the assistant does next.
      </Callout>
    </DocPage>
  );
}
