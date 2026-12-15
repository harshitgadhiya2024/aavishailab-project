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
    seoTitle: "What Is Endpoint Security? A Plain Guide",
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
    seoTitle: "What Is Shadow IT? Risks, Examples, Fixes",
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
    seoTitle: "What Is a Secure Web Gateway (SWG)?",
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
    seoTitle: "Endpoint Security vs MDM: The Difference",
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
    updated: "2026-12-15",
    body: `## Why do employees install personal VPNs?

Usually for ordinary reasons: to reach a site that is blocked at work, to stream from another country, or because an advert told them a VPN makes them "safer". Some people install them to get around monitoring.

Whatever the reason, a personal VPN or anonymizer routes traffic around your web policy. Category filtering, logging and download scanning can all stop applying.

## Why isn't a firewall rule enough?

Blocking VPN traffic on the office firewall only works **on the office network**. On home Wi-Fi, a hotel network or a mobile hotspot, the laptop never passes your firewall. Many VPNs also disguise their traffic as normal web traffic, which makes network-level blocking unreliable even in the office.

## What kinds of VPN and proxy tools are there?

People get around web filtering in five main ways. Each needs a different control:

| Tool | Example | How to stop it |
| --- | --- | --- |
| Desktop VPN app | Consumer VPN clients | Block the app on the device |
| VPN installer | A VPN setup file from the provider's website | Block the download |
| Browser extension | "Free VPN" or proxy extensions | Manage extensions with browser policy, and watch for installs |
| Proxy website | Sites that load other sites for you | Block the proxy category in your web filter |
| Anonymizer | Tor Browser | Block the app on the device |

A VPN set up by hand in the operating system's own network settings has no separate app to block. Taking away admin rights and checking network settings during audits help here.

## How do you block personal VPNs on work laptops?

1. **Block on the device.** Use an endpoint tool that recognises VPN clients and stops them from running, on any network.
2. **Block the installers.** Stop VPN setup files from downloading, so new clients never land.
3. **Block browser extensions.** Proxy and VPN extensions work inside the browser, so desktop app blocking alone misses them.
4. **Remove local admin rights where you can.** People who can't install software can't install most VPN clients.
5. **Write it into your acceptable use policy.** Say clearly that personal VPNs aren't allowed on company devices, and why.
6. **Stop the protection being removed.** Make sure employees can't simply uninstall or switch off the tool that does the blocking.
7. **Watch for attempts.** A blocked attempt is a chance for a conversation, not just a log entry.

## Can you block every VPN?

No tool recognises every VPN ever made, and new ones appear regularly. Combining the steps above, especially device-level blocking with fewer admin rights, closes the common routes. Logged attempts show you who is still trying.

## How can you tell if someone is using a personal VPN?

Look for these signs:

- **Blocked app attempts** in your endpoint tool's activity log.
- **VPN or proxy extensions** appearing in the browser.
- **A laptop that goes quiet** in your web filter's logs while the person is clearly working.
- **Visits to VPN provider websites** or downloads of VPN installers.

Treat the first sign as a question, not an accusation. Many people install a VPN for streaming, without thinking about work.

## What about the company VPN?

Some VPN apps, such as WireGuard and OpenVPN clients, are used by companies as well as consumers. Before you block VPNs, list the VPN your company uses and allow it explicitly, then test it on one laptop during a pilot. Otherwise people may lose access to company systems.

## Are VPNs legal in India?

Yes, using a VPN is legal in India. VPN providers that operate in India have record-keeping duties under CERT-In's 2022 directions, which led several consumer VPNs to remove their Indian servers. On a laptop your company owns, you can still set your own rules, and an acceptable use policy that bans personal VPNs is common.

## What should you tell employees?

Be direct: personal VPNs are blocked on company devices because they switch off the protections that keep company and customer data safe. Explain what they can do instead, such as asking IT to unblock a site they need for work. Our guide on [telling employees about endpoint monitoring](/knowledge-hub/telling-employees) covers the wider conversation.

## How does Aavishield block personal VPNs?

[Aavishield's VPN Control](/platform/vpn-control) is on by default from the moment a device enrolls, with nothing to configure. Known VPN and anonymizer apps, such as consumer VPN clients and Tor Browser, are closed as soon as they start, and the employee sees a notice explaining why. Known VPN browser extensions are detected and reported. Each attempt shows up in the console with the person and device, so you can follow up.

To close the web route too, add a web policy for the **VPN & Proxy** category, which covers proxy and VPN websites. VPN installer downloads are stopped on macOS and Windows. Removing the Aavishield agent needs admin approval, so it can't simply be uninstalled to get around the rules.

If your company uses a VPN that is on the default list, add an alert-only rule for it in Application Control. That replaces the block for the people it covers, and their use is still recorded.`,
    faqs: [
      { q: "Can an employer block VPNs on a work laptop?", a: "Yes. On company-owned devices, employers can block personal VPN apps, installers and extensions, ideally with a clear acceptable use policy that explains why." },
      { q: "Why do personal VPNs bypass web filtering?", a: "A VPN routes traffic through its own servers, around the filter. Category blocking, logging and download scanning may stop applying." },
      { q: "Does blocking VPNs on the firewall work for remote workers?", a: "No. A firewall only sees traffic on the office network. Remote laptops need VPN blocking on the device itself." },
      { q: "How do I know if an employee is using a VPN?", a: "Check your endpoint tool for blocked VPN app attempts and VPN browser extensions, and look for laptops that stop appearing in web filter logs while the person is working." },
      { q: "Is it legal to block VPNs on company laptops in India?", a: "Yes. VPNs are legal to use in India, but an employer can set rules for devices it owns. Put the rule in your acceptable use policy and tell employees why." },
      { q: "Does blocking personal VPNs affect the company VPN?", a: "It can. Some VPN apps, such as WireGuard or OpenVPN clients, are used by both consumers and companies. Check your company VPN during a pilot. In Aavishield, an admin can add an alert-only rule for the approved app, which replaces the default block for the people it covers." },
    ],
    next: [
      { href: "/platform/vpn-control", title: "VPN Control", body: "Personal VPNs and anonymizers, blocked by default." },
      { href: "/platform/application-control", title: "Application Control", body: "Stop specific desktop apps, by name or from what is installed." },
      { href: "/acceptable-use-policy", title: "Acceptable use policy", body: "How customers may use Aavishield's monitoring features." },
    ],
  },
  {
    slug: "endpoint-security-for-small-business-in-india",
    title: "Endpoint security for small businesses in India: options and costs",
    seoTitle: "Small Business Endpoint Security in India: Costs",
    description:
      "What a 10 to 50 laptop company in India needs from endpoint security, the main types of tool, and how to budget per device in rupees, with GST.",
    answer:
      "Most Indian companies with 10 to 50 laptops need three things: protection from malware, control over which websites and apps are used, and proof that devices are encrypted and patched. Budget per device per year, add 18% GST, and run a 14-day pilot on a few laptops before you buy.",
    short: "What a 10–50 laptop company needs, and how to budget in rupees.",
    keywords: ["endpoint security India", "endpoint security for small business India", "endpoint security price India", "antivirus for business India", "endpoint security INR", "web filtering India"],
    published: "2026-12-15",
    updated: "2026-12-15",
    body: `## What does a small company in India actually need?

For a company with 10 to 50 laptops, the risks are usually the same:

- **Malware and ransomware** arriving through downloads and email attachments.
- **Risky or time-wasting websites,** including gambling, piracy and phishing sites.
- **Unapproved apps,** such as remote-access tools, torrent clients and personal VPNs that switch off your other protections.
- **Lost or stolen laptops** with unencrypted disks.
- **Customer and audit questions** about how devices are secured, which come up more often since the Digital Personal Data Protection Act, 2023.

Most of these laptops now work from home or on mobile hotspots, so the protection has to run on the laptop itself, not only on the office firewall.

## What types of tool are there?

No single product type covers everything. The main ones are:

- **Antivirus and EDR** (for example Microsoft Defender for Business, Seqrite, ESET or Bitdefender): focus on detecting and responding to malware and attacks. EDR adds investigation tools for someone who will watch alerts.
- **Web filtering and secure web gateways** (for example Cloudflare Gateway or DNSFilter): control which websites can be opened, often through DNS.
- **Device management, or MDM** (for example Microsoft Intune or Jamf): enrol devices, push settings and apps, and lock or wipe a lost laptop.
- **Endpoint policy tools** such as Aavishield: one agent that filters the web, blocks apps and personal VPNs, scans downloads and checks device health, managed from one console.

Many companies combine two of these, for example Microsoft Defender with a policy tool, or an MDM with a web filter.

## How much should you budget per laptop?

Business endpoint security is sold either **per device** or **per user**, usually as a yearly subscription. Three things change the real cost:

1. **Per device or per user.** A per-user licence can cover several devices for the same person. A per-device price is simpler if every employee has one laptop.
2. **GST.** Prices in India are usually quoted before 18% GST. Add it when you compare.
3. **Minimums and bundles.** Some products have a minimum number of licences, or are only sold inside a larger bundle.

Check each vendor's current price page or ask a partner for a quote, and compare the yearly total for your real device count, with GST.

## What does Aavishield cost?

Aavishield is priced per device per year in rupees, plus 18% GST. Prices as of December 2026:

| Plan | Price per device per year | Devices | Includes |
| --- | --- | --- | --- |
| Essentials | ₹1,799 | 10 to 50 | Web filtering, VPN Control, malware scanning, device posture |
| Business | ₹3,599 | 10 to 50 | Everything in Essentials, plus Application Control, browser protection and per-group policies |
| Enterprise | from ₹5,499 | 51 and more | Everything in Business, plus activity monitoring and priority support |

For 25 laptops on Essentials, that is ₹44,975 a year, or ₹53,071 with GST. Monthly billing costs 20% more. See [current pricing](/pricing) for live prices.

## What is Aavishield not?

Aavishield is not an EDR or an MDM. It does not do incident investigation, remote wipe, USB control or patch deployment. If you need those, pair it with a tool that does, or choose that tool instead.

## How do you choose?

1. **Write down your top three problems.** For example: staff installing VPNs, no proof of encryption, and malware from downloads.
2. **Shortlist two tools** that solve those, on every operating system you use (Windows, macOS and Linux).
3. **Run a pilot** on 5 to 10 laptops for two weeks, including at least one laptop that works from home.
4. **Check support.** Ask who answers when something breaks, and in which time zone.
5. **Compare the yearly total with GST** for your real device count.`,
    faqs: [
      { q: "How much does endpoint security cost in India?", a: "It is usually sold per device or per user per year, plus 18% GST. Aavishield costs ₹1,799 to ₹3,599 per device per year for 10 to 50 devices, and from ₹5,499 for larger fleets." },
      { q: "Is Windows Defender enough for a small business?", a: "The free Defender built into Windows protects one PC against malware, but it has no central console, web category filtering or VPN blocking for a whole team. Business versions or a separate policy tool add those." },
      { q: "Do I need endpoint security if I have a firewall?", a: "Yes, if laptops leave the office. An office firewall only protects traffic on the office network, not on home Wi-Fi or mobile hotspots." },
      { q: "Is there a free trial?", a: "Aavishield has a free 14-day trial for up to 10 devices, with no credit card required." },
    ],
    next: [
      { href: "/pricing", title: "Pricing", body: "Per-device prices in rupees and dollars, with a cost calculator." },
      { href: "/platform", title: "Platform overview", body: "The six controls, on macOS, Windows and Linux." },
      { href: "/learn/endpoint-security-vs-mdm", title: "Endpoint security vs MDM", body: "Which one you need, and when you need both." },
    ],
  },
  {
    slug: "check-disk-encryption-and-firewall-on-company-laptops",
    title: "How do you check disk encryption and the firewall on every company laptop?",
    seoTitle: "Check Encryption and Firewall on Company Laptops",
    description:
      "Commands to check BitLocker, FileVault, LUKS and the firewall on Windows, macOS and Linux, and how to track every company laptop from one place.",
    answer:
      "On one laptop, a single command shows it: manage-bde and Get-NetFirewallProfile on Windows, fdesetup and socketfilterfw on macOS, lsblk and ufw on Linux. For a whole team, use a tool that checks every laptop automatically and lists the ones that fall short.",
    short: "Commands for Windows, macOS and Linux, and how to check a whole team.",
    keywords: ["check disk encryption company laptops", "check BitLocker status", "check FileVault status", "check firewall status laptops", "device compliance encryption firewall", "device posture"],
    published: "2026-12-15",
    updated: "2026-12-15",
    body: `## Why check encryption and the firewall?

**Disk encryption** keeps the data on a lost or stolen laptop unreadable without the password. **The firewall** blocks unwanted incoming connections, which matters most on public Wi-Fi. Auditors, customers' security questionnaires and data protection rules all ask about both, and "we think it's on" is not an answer.

## How do you check a Windows laptop?

Open PowerShell as administrator and run:

\`\`\`
manage-bde -status C:
Get-NetFirewallProfile | Select-Object Name, Enabled
\`\`\`

For encryption, look for **Protection Status: Protection On**. For the firewall, all three profiles (Domain, Private and Public) should show **True**. Without admin rights, open **Settings > Privacy & security > Device encryption** (or **BitLocker** on Pro editions) and **Windows Security > Firewall & network protection**.

## How do you check a Mac?

Open Terminal and run:

\`\`\`
fdesetup status
/usr/libexec/ApplicationFirewall/socketfilterfw --getglobalstate
\`\`\`

You want **FileVault is On** and **Firewall is enabled**. You can also look in **System Settings > Privacy & Security > FileVault** and **System Settings > Network > Firewall**.

## How do you check a Linux laptop?

Run:

\`\`\`
lsblk -o NAME,TYPE,MOUNTPOINT
sudo ufw status
\`\`\`

An encrypted disk shows a **crypt** device (LUKS) under the partition that holds your files. For the firewall, \`ufw\` should say **Status: active**. On Fedora and similar systems, use \`systemctl is-active firewalld\` instead, which should print **active**.

## How do you check every laptop at once?

Checking by hand works for five laptops, once. It doesn't work for 30 laptops every month, because settings change: someone turns the firewall off to make an app work, or a new laptop arrives unencrypted. Three options:

1. **A script and a spreadsheet.** Cheap, but it depends on people running it and sending results back.
2. **An MDM** (such as Microsoft Intune or Jamf), whose compliance reports show encryption and firewall status. It can also switch them on for you.
3. **An endpoint security tool with posture checks**, which reads the status on each laptop continuously and lists the devices that fall short.

Whichever you use, keep a short list of exceptions: which device, why, and until when. Auditors accept exceptions; they don't accept surprises.

## How does Aavishield check them?

[Aavishield's Device Posture](/platform/device-posture) checks each laptop automatically and shows, in the console, which devices fall short and why. It reads the same signals as the commands above:

- **Windows:** BitLocker on the system drive, the firewall on all profiles, screen lock, Windows Update and antivirus.
- **macOS:** FileVault, the application firewall, screen lock, macOS updates and antivirus.
- **Linux** (the .deb package, for Ubuntu and Debian): LUKS disk encryption and the firewall (ufw or firewalld). Screen lock, update and antivirus checks are not available on Linux yet.

Aavishield reports the status; it does not turn encryption or the firewall on for you. Use your MDM or the steps above to fix a device it flags.`,
    faqs: [
      { q: "How do I check if BitLocker is on?", a: "Run manage-bde -status C: in an administrator PowerShell window and look for Protection Status: Protection On, or open the BitLocker or Device encryption page in Settings." },
      { q: "How do I check if FileVault is on?", a: "Run fdesetup status in Terminal. It prints FileVault is On when the disk is encrypted." },
      { q: "How do I check the firewall on Linux?", a: "Run sudo ufw status on Ubuntu and Debian, or systemctl is-active firewalld on Fedora and similar systems." },
      { q: "Can I check encryption on all company laptops from one place?", a: "Yes. An MDM compliance report or an endpoint tool with posture checks, such as Aavishield's Device Posture, shows the status of every enrolled laptop in one console." },
    ],
    next: [
      { href: "/platform/device-posture", title: "Device Posture", body: "Disk encryption, firewall, updates and antivirus on every device." },
      { href: "/knowledge-hub/device-posture", title: "Device posture checks", body: "What each check means and how to read the results." },
      { href: "/learn/endpoint-security-vs-mdm", title: "Endpoint security vs MDM", body: "Which one you need, and when you need both." },
    ],
  },
  {
    slug: "monitor-employee-laptops-legally-in-india",
    title: "How do you monitor employee laptops legally in India?",
    seoTitle: "Monitor Employee Laptops Legally in India",
    description:
      "What Indian law expects when you monitor company laptops: the DPDP Act, a written policy, telling staff, collecting only what you need, and keeping it safe.",
    answer:
      "Monitor only company-owned devices, for a clear work purpose such as security. Write it into a policy, tell employees what is collected and who sees it, collect no more than you need, keep it secure and delete it on a schedule. Get legal advice for your own situation.",
    short: "The DPDP Act, policies, telling staff, and collecting only what you need.",
    keywords: ["employee monitoring India law", "is employee monitoring legal in India", "DPDP Act employee monitoring", "monitor employee laptops India", "employee privacy India", "workplace monitoring policy India"],
    published: "2026-12-15",
    updated: "2026-12-15",
    body: `This page is general information, not legal advice. Laws and rules change, so check your own situation with a lawyer.

## Is it legal to monitor employee laptops in India?

Generally yes, on **company-owned devices** and for **legitimate work purposes** such as security, protecting confidential information and meeting customer or audit requirements. What matters is how you do it: openly, in proportion to the purpose, and with the data kept safe.

## Which laws apply?

- **The Digital Personal Data Protection Act, 2023 (DPDP Act).** Monitoring data, such as websites visited, apps used and screenshots, is personal data. The Act recognises certain employment purposes as a legitimate use of personal data, but you still have duties: use it only for the stated purpose, keep it accurate and secure, and delete it when it is no longer needed. The DPDP Rules were notified in November 2025, and most obligations phase in over the following 18 months.
- **The Information Technology Act, 2000,** which covers unauthorised access to computers and data, and requires reasonable security practices for sensitive personal data.
- **The constitutional right to privacy,** recognised by the Supreme Court in 2017. Its idea of proportionality, collecting no more than the purpose needs, is a good test for any monitoring.
- **Your own employment contracts and policies,** which set what employees have agreed to.

## What should a monitoring policy say?

Write it down before you switch anything on. Cover at least:

1. **Which devices** are covered: company-owned laptops and desktops, not personal phones.
2. **What is collected:** for example blocked websites, blocked apps, device health, and, only if you need it, screenshots or app usage.
3. **Why:** the specific purpose, such as security or protecting client data.
4. **Who can see it:** named roles, not "management".
5. **How long it is kept,** and how it is deleted.
6. **How employees can ask questions** or raise a concern.

Ask employees to read and acknowledge it, for example as part of joining or of the IT policy.

## What should you avoid?

- **Hidden monitoring.** Secret tracking damages trust and is hard to justify as proportionate.
- **Personal devices.** Monitoring a phone or laptop the employee owns needs much more care. Most companies don't.
- **Collecting everything "just in case".** Keystroke logging, webcam or microphone capture and constant screenshots are rarely proportionate for ordinary security needs.
- **Using data for another purpose** than the one you told people about.
- **Keeping data forever.** Set a retention period and stick to it.

## How do you tell employees?

Be direct and specific. A short message works best: what the tool does, why the company uses it, what it does not do, who can see the data and how long it is kept. Our guide on [telling employees about Aavishield](/knowledge-hub/telling-employees) has a suggested message.

## How does Aavishield help you stay proportionate?

- **Employees install the agent themselves** from their own portal, so nobody finds it on their laptop by surprise.
- **Allowed website visits are not logged.** Only blocked and alerted visits are recorded, with the person and device.
- **Screenshots and app usage are off by default.** [Activity Monitoring](/platform/activity-monitoring) is switched on per device, with settings for the interval, blur and how long data is kept.
- **Only authorised admins** of your organisation can see monitoring data. Screenshots are served through short-lived links.
- Aavishield does **not** record what people type. On monitored devices it counts keyboard and mouse activity, to show how active a session was, but never which keys were pressed. It does not use the webcam or the microphone.

Our [acceptable use policy](/acceptable-use-policy) requires customers to tell employees what is monitored.`,
    faqs: [
      { q: "Can an employer in India monitor employees' computers?", a: "Generally yes, on company-owned devices and for legitimate work purposes such as security, provided it is done openly, proportionately and with the data kept secure. Get legal advice for your situation." },
      { q: "Do employees have to consent to monitoring under the DPDP Act?", a: "The DPDP Act recognises certain employment purposes as a legitimate use that may not need separate consent, but you still have to use the data only for that purpose, keep it secure and delete it when it is no longer needed. Telling employees clearly is good practice either way." },
      { q: "Can I monitor an employee's personal laptop or phone?", a: "It needs much more care and is rarely proportionate. Most companies limit monitoring to devices the company owns." },
      { q: "Is taking screenshots of employee screens legal?", a: "It can be, on company devices, if employees are told and it is proportionate to a clear purpose. Keep the interval reasonable, blur where possible, limit who can see the images and delete them on a schedule." },
    ],
    next: [
      { href: "/platform/activity-monitoring", title: "Activity Monitoring", body: "Screenshots and app usage, off by default and switched on per device." },
      { href: "/knowledge-hub/telling-employees", title: "Telling employees", body: "What to cover, with a suggested message." },
      { href: "/acceptable-use-policy", title: "Acceptable use policy", body: "How customers may use Aavishield's monitoring features." },
    ],
  },
  {
    slug: "what-is-device-posture",
    title: "What is device posture?",
    seoTitle: "What Is Device Posture? Checks, Scores and Uses",
    description:
      "Device posture is the security health of a laptop: encryption, firewall, screen lock, updates and antivirus. What is checked, how it is scored, and why.",
    answer:
      "Device posture is the security health of a device at a given moment: whether the disk is encrypted, the firewall is on, the screen locks, the operating system is up to date and antivirus is running. A posture check reads these settings on every laptop and flags the ones that fall short.",
    short: "The five checks, how scores work, and why auditors ask.",
    keywords: ["what is device posture", "device posture check", "device posture assessment", "endpoint posture", "device compliance", "device health check"],
    published: "2026-12-15",
    updated: "2026-12-15",
    body: `## What does device posture mean?

**Posture** is the state a device is in right now. A laptop with an encrypted disk, the firewall on, a screen that locks after a few minutes, current updates and working antivirus has a **good posture**. One with the firewall switched off and months of missed updates has a poor one.

Posture changes all the time: someone turns the firewall off to make an app work, skips an update, or gets a new laptop that was never encrypted. That is why it is checked continuously, not once a year.

## What is usually checked?

Five checks cover what auditors and customers ask about most:

| Check | Why it matters |
| --- | --- |
| Disk encryption | A lost or stolen laptop's data stays unreadable |
| Firewall | Unwanted incoming connections are blocked, especially on public Wi-Fi |
| Screen lock | An unattended laptop locks itself |
| Operating system updates | Known security holes are patched |
| Antivirus | Known malware is caught |

Some tools add more, such as whether the device is managed, whether it has a supported OS version, or whether a password is set.

## How is posture measured?

Most tools give each device either a **pass or fail per check**, or a **score**. A score weights the checks that matter most, so a missing disk encryption counts for more than a slow screen lock. Devices below a threshold are flagged for someone to fix.

## What is device posture used for?

- **Audits and questionnaires:** show encryption and update status for every device, instead of collecting screenshots from employees.
- **Finding weak devices early:** spot the laptop with its firewall off before it causes a problem.
- **New devices:** check a new laptop meets your baseline as soon as it is set up.
- **Access decisions:** some companies only let healthy devices reach sensitive systems. This is often called "conditional access" or zero trust, and needs a tool that can block access, not only report.

## Is device posture the same as MDM compliance?

They overlap. An **MDM** can both check settings and switch them on, for example by turning on BitLocker. A **posture check** in an endpoint security tool usually reports what is wrong and leaves the fix to IT or the employee. Many companies use both: the MDM to enforce, the posture check as an independent record. See [endpoint security vs MDM](/learn/endpoint-security-vs-mdm).

## How does Aavishield check device posture?

[Aavishield's Device Posture](/platform/device-posture) checks every enrolled laptop about once a minute while it is online and gives it a score out of 100:

| Check | Points |
| --- | --- |
| Disk encryption | 30 |
| Firewall | 20 |
| OS updates | 20 |
| Screen lock | 15 |
| Antivirus | 15 |

A device passes at 80 or more. All five checks run on macOS and Windows. On Linux, disk encryption and the firewall are checked; the other three aren't available yet. Aavishield reports what needs fixing; it does not change device settings or block access based on the score. The [device posture guide](/knowledge-hub/device-posture) explains each check in detail.`,
    faqs: [
      { q: "What is a device posture check?", a: "An automatic check of a device's security settings, such as disk encryption, firewall, screen lock, updates and antivirus, usually repeated continuously and reported to a central console." },
      { q: "What is a good device posture score?", a: "It depends on the tool. In Aavishield, a device passes at 80 out of 100 or more, shows a warning from 50 to 79, and needs attention below 50." },
      { q: "Does a posture check fix problems?", a: "Usually not. Most posture checks report the problem and leave the fix to IT or the employee. An MDM can enforce settings such as encryption." },
      { q: "Why do auditors ask about device posture?", a: "Encrypted disks, firewalls, screen locks, updates and antivirus are basic controls in frameworks such as ISO 27001 and SOC 2. A posture report is evidence that they are in place on every device." },
    ],
    next: [
      { href: "/platform/device-posture", title: "Device Posture", body: "Disk encryption, firewall, updates and antivirus on every device." },
      { href: "/learn/check-disk-encryption-and-firewall-on-company-laptops", title: "Check encryption and firewall", body: "The commands for Windows, macOS and Linux." },
      { href: "/knowledge-hub/device-posture", title: "Device posture guide", body: "Each check, the score and how to fix a failing device." },
    ],
  },
];

export const getLearnPage = (slug: string) => learnPages.find((p) => p.slug === slug);
