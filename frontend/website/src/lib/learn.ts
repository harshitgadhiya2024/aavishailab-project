/*
 * "Learn" explainers: plain answers to the questions people type into search
 * engines and AI assistants before they compare products. Each page opens
 * with a short, direct answer, uses question-style headings, and only says
 * what Aavishield actually does today (see lib/content.ts for the controls).
 *
 * Bodies use the same Markdown as the CMS (lib/markdown.tsx). When a page
 * changes in substance, bump `updated`: it is shown on the page and used in
 * the sitemap and Article schema.
 */

export type LearnLink = { href: string; title: string; body: string };

export type LearnPage = {
  slug: string;
  /** H1, phrased as the question people search for. */
  title: string;
  /** <title> tag, without the " | Aavishield" suffix. */
  seoTitle: string;
  /** Meta description, 120 to 160 characters. */
  description: string;
  /** Two or three sentences that answer the question on their own. */
  answer: string;
  /** Short label for cards and menus. */
  short: string;
  keywords: string[];
  published: string;
  updated: string;
  body: string;
  faqs: { q: string; a: string }[];
  /** Where Aavishield fits: product pages to read next. */
  next: LearnLink[];
};

export const learnPages: LearnPage[] = [
  {
    slug: "what-is-endpoint-security",
    title: "What is endpoint security?",
    seoTitle: "What Is Endpoint Security? A Plain Guide for Companies",
    description:
      "Endpoint security protects company laptops and desktops wherever they are used. What it covers, how it differs from antivirus, and how to choose a tool.",
    answer:
      "Endpoint security is software that protects the laptops and desktops your company owns, wherever people use them. An agent on each device enforces security policy, such as which websites, apps and downloads are allowed, and reports what it blocked to one console.",
    short: "What it covers, how it differs from antivirus, and how to choose.",
    keywords: ["what is endpoint security", "endpoint security", "endpoint protection", "endpoint security for small business", "endpoint security vs antivirus"],
    published: "2026-12-07",
    updated: "2026-12-07",
    body: `## What does "endpoint" mean?

An **endpoint** is any device that connects to your company's data: laptops, desktops, and sometimes phones and servers. Endpoint security is about the laptops and desktops your employees work on every day.

These devices used to sit behind the office firewall. Today they move between the office, home Wi-Fi, hotels and mobile hotspots, so the device itself has to carry the protection.

## What does endpoint security usually include?

Most endpoint security products combine several of these controls:

- **Web filtering:** blocking risky or unapproved websites by category or domain.
- **Application control:** stopping specific desktop apps, such as remote-access tools or torrent clients, from running.
- **Malware protection:** scanning files and downloads for known and suspicious threats.
- **VPN and proxy blocking:** stopping personal VPNs and anonymizers that switch other rules off.
- **Device posture:** checking disk encryption, the firewall, OS updates and antivirus on each device.
- **Logging and reporting:** recording what was allowed and blocked, against the person and device.

Larger security teams may also use **EDR** (endpoint detection and response) tools that record detailed system activity for threat hunting. Those are a separate category, usually run by a dedicated security team.

## How is endpoint security different from antivirus?

Antivirus looks at files and asks one question: is this malicious? Endpoint security is broader. It also controls **what people can do** on the device: which sites they can open, which apps can run, whether a VPN can bypass your rules, and whether the device itself is healthy enough to use for work.

Many companies run both. A good endpoint security tool checks that antivirus is present and running, rather than replacing it.

## How is it different from network security?

Network security, such as an office firewall, protects traffic that passes through a network you control. When a laptop leaves the office, that protection stays behind.

Endpoint security runs **on the device**, so the same rules apply on any network. That's why it matters for remote and hybrid teams.

## Who needs endpoint security?

Any company whose people handle customer data, financial records, source code or confidential documents on laptops. It matters most when:

- people work from home or travel,
- you have no dedicated IT security team,
- clients or auditors ask how company devices are protected,
- employees can install their own software.

## How do you choose an endpoint security tool?

Ask these questions before you buy:

1. **Does it work on every operating system you use?** Mixed Mac, Windows and Linux fleets are common.
2. **Does it enforce policy off the office network?** Test it on home Wi-Fi, not just in the office.
3. **Can a personal VPN switch it off?** Install a free VPN on a test laptop and see what happens.
4. **How long does rollout take?** Look for a native installer and no hardware or network changes.
5. **What does it cost per device per year?** Check the minimum device count and whether there is a free trial.
6. **What do employees see?** Clear, honest messages make rollout much easier.

## How does Aavishield approach endpoint security?

Aavishield is one agent for macOS, Windows and Linux. It enforces [web filtering](/platform/web-gateway), [application control](/platform/application-control), [VPN blocking](/platform/vpn-control), [download scanning](/platform/malware-scanning) and [device posture checks](/platform/device-posture) on any network, and records every decision in one console. You can try it free for 14 days on up to 10 devices.`,
    faqs: [
      { q: "What is endpoint security in simple terms?", a: "Software on each company laptop and desktop that enforces your security rules, such as which websites, apps and downloads are allowed, wherever the device is used." },
      { q: "Is endpoint security the same as antivirus?", a: "No. Antivirus checks files for malware. Endpoint security is broader: it also controls web access, apps, VPNs and device health. Many companies use both." },
      { q: "Do small companies need endpoint security?", a: "Yes, if employees handle customer or business data on laptops. Small companies often have no security team, so a tool that enforces policy automatically matters even more." },
      { q: "Does endpoint security work when employees work from home?", a: "Yes. It runs on the device, so the same rules apply on home Wi-Fi, hotel networks and mobile hotspots." },
    ],
    next: [
      { href: "/platform", title: "The Aavishield platform", body: "One agent, six controls, one console." },
      { href: "/solutions/remote-workforce-security", title: "Remote workforce security", body: "The same rules at home, in the office and on the road." },
      { href: "/pricing", title: "Pricing", body: "Per device per year, with a free 14-day trial." },
    ],
  },
  {
    slug: "what-is-shadow-it",
    title: "What is shadow IT?",
    seoTitle: "What Is Shadow IT? Risks, Examples and How to Manage It",
    description:
      "Shadow IT is software and services employees use without IT approval. Common examples, why it is risky, and practical steps to find and control it.",
    answer:
      "Shadow IT is any app, website or online service that employees use for work without IT's approval or knowledge. Common examples are personal file-sharing sites, unapproved AI tools, remote-access apps and personal VPNs.",
    short: "Examples, risks and practical steps to find and control it.",
    keywords: ["what is shadow IT", "shadow IT", "shadow IT examples", "shadow IT risks", "unapproved software", "shadow AI"],
    published: "2026-12-07",
    updated: "2026-12-07",
    body: `## Why does shadow IT happen?

People reach for whatever gets the job done. If the approved tool is slow, missing or hard to get, they find another one, often free and a few clicks away. Most shadow IT isn't malicious. It's someone trying to finish their work.

## What are common examples of shadow IT?

- **Personal file sharing:** WeTransfer, personal Google Drive or Dropbox used to send company files.
- **Unapproved AI tools:** pasting customer data, contracts or code into AI chat tools the company hasn't reviewed. This is often called "shadow AI".
- **Remote-access tools:** AnyDesk or TeamViewer installed to reach a work laptop from home.
- **Personal VPNs and proxies:** used to get around web rules, which also switches those rules off.
- **Messaging apps:** WhatsApp Web or personal email used for work conversations and files.
- **Unvetted desktop apps:** browser extensions, converters and utilities downloaded from anywhere.

## Why is shadow IT a risk?

- **Data leaves your control.** Files sent through personal services can't be tracked, recovered or deleted when someone leaves.
- **Unknown security.** You don't know how the service stores data, who can see it, or whether it has been breached.
- **Malware.** Free tools and cracked software are a common way malware arrives.
- **Compliance.** Clients and auditors expect you to know where their data goes. Shadow IT makes that impossible to answer.
- **Blind spots.** When something goes wrong, there are no logs to investigate.

## How do you find shadow IT?

Start by looking, not blocking:

1. **List installed apps** on every company device. Most surprises show up here.
2. **Review web activity by category,** such as file sharing, AI tools and remote access.
3. **Ask teams** which tools they rely on and why. The answers show where approved tools fall short.

## How do you manage shadow IT without slowing people down?

1. **Approve good alternatives first.** If people need file sharing or an AI assistant, give them a sanctioned one.
2. **Block the riskiest categories,** such as personal file transfer, remote-access tools and personal VPNs.
3. **Explain the rules.** Tell employees what is blocked and why before you switch it on.
4. **Review regularly.** New tools appear every month, so check app inventory and web logs on a schedule.

## How does Aavishield help with shadow IT?

Aavishield's agent reports the applications installed on each device, so you can see what is actually in use. You can then [block specific apps](/platform/application-control) by name or from that inventory, [block websites by category](/platform/web-gateway), including AI tools and file sharing, and rely on [VPN blocking](/platform/vpn-control) that is on by default. Every blocked attempt is logged against the person and device.`,
    faqs: [
      { q: "What is shadow IT in simple terms?", a: "Apps, websites and services employees use for work without IT's approval, such as personal file-sharing sites or unapproved AI tools." },
      { q: "What is shadow AI?", a: "A kind of shadow IT where employees use AI tools the company hasn't approved, often by pasting company or customer data into them." },
      { q: "Is shadow IT always bad?", a: "Not always. It often shows where approved tools fall short. The risk is that company data ends up in services you can't see or control." },
      { q: "How do you stop shadow IT?", a: "Find what is in use, approve good alternatives, block the riskiest categories and apps, explain the rules to employees, and review regularly." },
    ],
    next: [
      { href: "/platform/application-control", title: "Application Control", body: "Stop specific desktop apps, by name or from what is installed." },
      { href: "/platform/web-gateway", title: "Web Gateway", body: "Block and log sites by category or domain." },
      { href: "/solutions", title: "Solutions", body: "The problems Aavishield is built to solve." },
    ],
  },
  {
    slug: "what-is-a-secure-web-gateway",
    title: "What is a secure web gateway?",
    seoTitle: "What Is a Secure Web Gateway (SWG)? How It Works",
    description:
      "A secure web gateway filters web traffic to block risky sites and downloads. How cloud, appliance and endpoint gateways differ, and which fits your team.",
    answer:
      "A secure web gateway (SWG) sits between your users and the internet and checks every web request against your policy. It blocks risky or unapproved websites and downloads, and logs what was allowed and blocked.",
    short: "How web gateways work, and the three ways to deploy one.",
    keywords: ["what is a secure web gateway", "secure web gateway", "SWG", "web filtering", "web gateway for remote workers"],
    published: "2026-12-07",
    updated: "2026-12-07",
    body: `## What does a secure web gateway do?

A secure web gateway, often shortened to **SWG**, enforces your company's rules for using the web. Typical features are:

- **URL and category filtering:** block whole categories, such as gambling, social media or unapproved AI tools, or individual domains.
- **Allow and block lists:** always allow the sites your business depends on, and always block the ones you never want.
- **Download protection:** scan files before they reach the device.
- **Logging:** record each allowed and blocked visit, against the person and device.

## How does a secure web gateway work?

Each web request is checked before it reaches the internet:

1. **Intercept:** the gateway sees the request, such as a visit to a website or a file download.
2. **Decide:** it compares the domain, its category and the file against your policy.
3. **Enforce and record:** it allows or blocks the request, and logs the decision.

## What are the main types of secure web gateway?

| Type | Where it runs | Good for | Watch out for |
| --- | --- | --- | --- |
| Appliance | A box in your office or data centre | Offices where everyone is on-site | Does nothing once a laptop leaves the office |
| Cloud SWG | A provider's cloud; traffic is routed to it | Large companies with a network team | Setup, routing and per-user pricing can be heavy for smaller teams |
| Endpoint-based | An agent on each device | Remote and hybrid teams, mixed operating systems | The agent must be installed on every device |

## Is a secure web gateway the same as a firewall?

No. A firewall mainly decides which network connections are allowed, by address and port. A secure web gateway understands **web requests**: which website, which category, which file. Most companies use both.

## Is a secure web gateway the same as a VPN?

No. A VPN creates an encrypted tunnel, and doesn't by itself decide which sites are allowed. Some companies send remote traffic back to the office over a VPN so an office gateway can filter it, which makes everything slower. An endpoint-based gateway filters on the device instead, with no backhaul.

Personal VPNs are also a common way to **bypass** web filtering, so a gateway needs to be paired with [VPN blocking](/learn/how-to-block-personal-vpns-on-work-laptops).

## Which type of secure web gateway is right for a small or mid-sized company?

If your people work from home or travel, and you don't have a network team, an endpoint-based gateway is usually the simplest fit. Nothing to rack, no traffic routing to set up, and the same rules on every network.

## How does Aavishield's web gateway work?

Aavishield's [Web Gateway](/platform/web-gateway) runs inside the agent on each macOS, Windows or Linux device. It checks each request against a signed policy bundle by domain and category, enforces your rules on any network, and logs every decision in the console. Downloads are [scanned as they arrive](/platform/malware-scanning), and personal VPNs are [blocked by default](/platform/vpn-control).`,
    faqs: [
      { q: "What does SWG stand for?", a: "Secure web gateway: a service that checks web requests against company policy, blocks risky sites and downloads, and logs what happened." },
      { q: "What is the difference between a secure web gateway and a firewall?", a: "A firewall controls network connections by address and port. A secure web gateway understands web requests: the site, its category and the files being downloaded." },
      { q: "Do remote workers need a secure web gateway?", a: "Yes, if you want the same web rules at home as in the office. An endpoint-based gateway enforces policy on the laptop itself, on any network." },
      { q: "Can a personal VPN bypass a secure web gateway?", a: "Often, yes. That's why a web gateway should be paired with VPN blocking on the device." },
    ],
    next: [
      { href: "/platform/web-gateway", title: "Web Gateway", body: "Category and domain filtering on every device, on every network." },
      { href: "/platform/malware-scanning", title: "Malware Scanning", body: "Downloads are scanned before they finish landing on disk." },
      { href: "/platform/vpn-control", title: "VPN Control", body: "Personal VPNs and anonymizers, blocked by default." },
    ],
  },
  {
    slug: "endpoint-security-vs-mdm",
    title: "Endpoint security vs MDM: what's the difference?",
    seoTitle: "Endpoint Security vs MDM: What's the Difference?",
    description:
      "MDM manages and configures devices; endpoint security enforces security policy on them. A side-by-side comparison, and when a company needs one or both.",
    answer:
      "MDM (mobile device management) is for managing devices: setting them up, installing apps and pushing settings and updates. Endpoint security is for protecting them: controlling which websites, apps and downloads are allowed, and blocking ways around those rules. Many companies use both.",
    short: "A side-by-side comparison, and when you need one or both.",
    keywords: ["endpoint security vs MDM", "MDM vs endpoint security", "what is MDM", "do I need MDM", "endpoint management vs endpoint security"],
    published: "2026-12-07",
    updated: "2026-12-07",
    body: `## What is MDM?

**MDM** stands for mobile device management. Despite the name, modern MDM tools manage laptops and desktops as well as phones. They help IT:

- set up new devices,
- install and update approved apps,
- push settings, such as Wi-Fi, passwords and encryption,
- lock or wipe a lost device.

Microsoft Intune, Jamf and Kandji are well-known examples.

## What is endpoint security?

Endpoint security enforces **security policy** on each device and records what happens: which websites can be opened, which apps can run, whether a personal VPN can switch your rules off, whether downloads are safe, and whether the device is healthy. See [What is endpoint security?](/learn/what-is-endpoint-security) for a full explanation.

## How do endpoint security and MDM compare?

| | MDM | Endpoint security |
| --- | --- | --- |
| Main job | Manage and configure devices | Enforce security policy and record events |
| Typical features | Enrollment, app installs, settings, remote lock and wipe | Web filtering, app blocking, VPN blocking, download scanning, posture checks |
| Answers the question | "Is this device set up correctly?" | "What is this device allowed to do, and what did it try?" |
| Web activity | Usually not filtered or logged | Filtered by category and logged |
| Personal VPNs | Can restrict some settings | Blocks known VPN apps and flags VPN extensions |
| Who uses it | IT administrators | IT and security owners |

## Do you need both endpoint security and MDM?

It depends on what you need to control:

- **MDM alone** suits companies whose main need is setting up devices and pushing updates.
- **Endpoint security alone** suits companies whose main need is controlling web access, apps and VPNs, especially for remote teams, and who already set devices up by hand or with built-in tools.
- **Both** suits companies with many devices, compliance requirements or a mix of company and remote work.

They overlap in a few places, such as checking disk encryption. That overlap is useful: two independent views of the same setting.

## Can MDM replace endpoint security?

Usually not. MDM can enforce settings, but it typically doesn't filter web traffic by category, scan downloads, block personal VPN clients and extensions, or keep a log of what each person tried to open.

## Can endpoint security replace MDM?

Usually not either. Endpoint security tools typically don't install your business apps, configure Wi-Fi or wipe a lost laptop.

## Where does Aavishield fit?

Aavishield is endpoint security, not an MDM. One agent on macOS, Windows and Linux enforces [web filtering](/platform/web-gateway), [application control](/platform/application-control), [VPN blocking](/platform/vpn-control), [download scanning](/platform/malware-scanning) and [device posture checks](/platform/device-posture). If you already use an MDM, keep it for setting devices up and updating them; Aavishield adds the security controls and the record of what each device did.`,
    faqs: [
      { q: "What is the difference between MDM and endpoint security?", a: "MDM manages devices: setup, apps, settings, lock and wipe. Endpoint security protects them: it controls web access, apps, VPNs and downloads, and logs what happens." },
      { q: "Is MDM a security tool?", a: "Partly. MDM can enforce security settings such as passwords and encryption, but it usually doesn't filter web traffic, scan downloads or block personal VPNs." },
      { q: "Do small companies need MDM?", a: "Not always. If you have few devices and set them up by hand, endpoint security may cover your main risks. MDM becomes useful as the number of devices grows." },
      { q: "Is Aavishield an MDM?", a: "No. Aavishield is endpoint security. If you already use an MDM, keep it for setting devices up and updating them, and use Aavishield for the security controls." },
    ],
    next: [
      { href: "/why-aavishield", title: "Why Aavishield", body: "One agent instead of four separate tools." },
      { href: "/platform/device-posture", title: "Device Posture", body: "Disk encryption, firewall, OS patch level and antivirus, checked on every device." },
      { href: "/how-it-works", title: "How it works", body: "From install to first event in an afternoon." },
    ],
  },
  {
    slug: "how-to-block-personal-vpns-on-work-laptops",
    title: "How do you block personal VPNs on work laptops?",
    seoTitle: "How to Block Personal VPNs on Work Laptops",
    description:
      "Why employees install personal VPNs, why firewall rules alone don't stop them, and the steps that work: device-level blocking, admin rights, clear rules.",
    answer:
      "Block personal VPNs on the laptop itself, not just on the office network. Stop known VPN apps, installers and browser extensions on each device, remove local admin rights where you can, and tell employees why VPNs aren't allowed on work devices.",
    short: "Why firewall rules aren't enough, and the steps that work.",
    keywords: ["block personal VPN on work laptop", "how to block VPN", "block VPN on company devices", "stop employees using VPN", "VPN bypass web filter"],
    published: "2026-12-07",
    updated: "2026-12-07",
    body: `## Why do employees install personal VPNs?

Usually for ordinary reasons: to reach a site that is blocked at work, to stream from another country, or because an advert told them a VPN makes them "safer". Some people install them to get around monitoring.

Whatever the reason, a personal VPN or anonymizer routes traffic around your web policy. Category filtering, logging and download scanning can all stop applying.

## Why isn't a firewall rule enough?

Blocking VPN traffic on the office firewall only works **on the office network**. On home Wi-Fi, a hotel network or a mobile hotspot, the laptop never passes your firewall. Many VPNs also disguise their traffic as normal web traffic, which makes network-level blocking unreliable even in the office.

## How do you block personal VPNs on work laptops?

1. **Block on the device.** Use an endpoint tool that recognises VPN clients and stops them from running, on any network.
2. **Block the installers.** Stop VPN setup files from downloading, so new clients never land.
3. **Block browser extensions.** Proxy and VPN extensions work inside the browser, so desktop app blocking alone misses them.
4. **Remove local admin rights where you can.** People who can't install software can't install most VPN clients.
5. **Write it into your acceptable use policy.** Say clearly that personal VPNs aren't allowed on company devices, and why.
6. **Watch for attempts.** A blocked attempt is a chance for a conversation, not just a log entry.

## Can you block every VPN?

No tool recognises every VPN ever made, and new ones appear regularly. Combining the steps above, especially device-level blocking with fewer admin rights, closes the common routes. Logged attempts show you who is still trying.

## What should you tell employees?

Be direct: personal VPNs are blocked on company devices because they switch off the protections that keep company and customer data safe. Explain what they can do instead, such as asking IT to unblock a site they need for work. Our guide on [telling employees about endpoint monitoring](/knowledge-hub/telling-employees) covers the wider conversation.

## How does Aavishield block personal VPNs?

[Aavishield's VPN Control](/platform/vpn-control) is on by default from the moment a device enrolls, with nothing to configure. Known VPN and anonymizer apps, such as consumer VPN clients and Tor Browser, are closed as soon as they start, and the employee sees a notice explaining why. Known VPN browser extensions are detected and reported. Each attempt shows up in the console with the person and device, so you can follow up.

To close the web route too, add a web policy for the **VPN & Proxy** category, which covers proxy and VPN websites.`,
    faqs: [
      { q: "Can an employer block VPNs on a work laptop?", a: "Yes. On company-owned devices, employers can block personal VPN apps, installers and extensions, ideally with a clear acceptable use policy that explains why." },
      { q: "Why do personal VPNs bypass web filtering?", a: "A VPN routes traffic through its own servers, around the filter. Category blocking, logging and download scanning may stop applying." },
      { q: "Does blocking VPNs on the firewall work for remote workers?", a: "No. A firewall only sees traffic on the office network. Remote laptops need VPN blocking on the device itself." },
      { q: "Does blocking personal VPNs affect the company VPN?", a: "It can. Some VPN apps, such as WireGuard or OpenVPN clients, are used by both consumers and companies. Check your company VPN during a pilot. In Aavishield, an admin can add an alert-only rule for the approved app, which replaces the default block for the people it covers." },
    ],
    next: [
      { href: "/platform/vpn-control", title: "VPN Control", body: "Personal VPNs and anonymizers, blocked by default." },
      { href: "/platform/application-control", title: "Application Control", body: "Stop specific desktop apps, by name or from what is installed." },
      { href: "/acceptable-use-policy", title: "Acceptable use policy", body: "How customers may use Aavishield's monitoring features." },
    ],
  },
];

export const getLearnPage = (slug: string) => learnPages.find((p) => p.slug === slug);
