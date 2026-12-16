---
kind: blog
slug: new-employee-laptop-security-checklist
title: A laptop security checklist for every new joiner
excerpt: The first week is when a new laptop is least protected. This checklist covers what to check and switch on before a new hire or contractor touches company data, and what to do when they leave.
category: Endpoint security
tags: onboarding, offboarding, checklist, device posture
author: Harshit Patel
cover: /images/blog/onboarding-hero.jpg
thumbnail: /images/blog/onboarding-thumb.jpg
seo_title: New Employee Laptop Security Checklist
seo_description: A practical laptop security checklist for onboarding new employees and contractors: encryption, firewall, updates, web policy, and a clean offboarding.
published: 2026-12-16
---
New hires want to start working on day one. That is good for the business and risky for security: laptops get used before anyone checks how they are set up. Contractors may arrive on machines IT has never seen.

Here is the checklist we suggest, in the order it matters.

## Before day one

- **Add the person once.** Create their account and put them in the right team, so the right policy applies the moment their device enrolls.
- **Decide company or personal device.** If contractors bring their own laptop, decide now whether that is allowed and what they may access from it.
- **Prepare a short welcome note** that explains what is installed on the laptop and why. Our guide on [telling employees about monitoring](/knowledge-hub/telling-employees) has wording you can reuse.

## On day one

1. **Install the agent.** The employee signs in to the employee portal, downloads the installer for macOS, Windows or Linux, and runs it. The device enrolls and pulls its policy. See [install the agent](/knowledge-hub/install-the-agent).
2. **Check disk encryption.** FileVault on Mac, BitLocker on Windows, LUKS on Linux. A lost laptop without encryption is a data breach.
3. **Check the firewall** is switched on.
4. **Check operating system updates.** A new laptop that sat in a box for months may be far behind.
5. **Check antivirus is running.** The built-in one is fine.
6. **Confirm the web policy applies.** Open a site from a blocked category and check the block page appears.

With [device posture](/platform/device-posture), steps 2 to 5 are checked automatically, and devices that fall short appear on the console with what needs fixing.

## In the first week

- Review the device in the console: is it online, reporting, and compliant?
- Look at any blocked events. A burst of blocks usually means the policy needs a small exception for that role, not that the person did something wrong.
- If they need access to a blocked site for work, they can send an access request with a reason.

## When they leave

Offboarding is where devices get forgotten.

- **Collect the laptop** or confirm the personal device no longer has company data.
- **Remove the person** from your organisation so their account no longer signs in.
- **Uninstall the agent properly.** Uninstalling needs admin approval in Aavishield, and the event is recorded, so you know which device left and when.
- **Check the device report** for anything still listed against them.

## Print this

| Step | When | Who |
| --- | --- | --- |
| Account and team | Before day one | IT |
| Agent installed | Day one | Employee |
| Encryption, firewall, updates, antivirus | Day one | Checked automatically |
| Web policy confirmed | Day one | IT |
| Device review | First week | IT |
| Offboarding | Last day | IT and manager |

For the bigger picture, see how Aavishield handles [contractors and new joiners](/solutions/contractors-and-byod).
