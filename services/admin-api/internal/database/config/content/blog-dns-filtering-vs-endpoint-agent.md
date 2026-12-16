---
kind: blog
slug: dns-filtering-vs-endpoint-web-filtering
title: DNS filtering vs an endpoint agent: which web filter works for remote teams?
excerpt: DNS filters are cheap and quick to set up, but they stop working the moment a laptop leaves the office or switches DNS. Here is how the two approaches compare, and when each one is enough.
category: Web security
tags: web filtering, dns filtering, remote work, comparison
author: Harshit Patel
cover: /images/blog/dns-vs-agent-hero.jpg
thumbnail: /images/blog/dns-vs-agent-thumb.jpg
seo_title: DNS Filtering vs Endpoint Web Filtering Compared
seo_description: DNS filtering vs an endpoint agent for web filtering: how each works, where each breaks for remote teams, and which one a small IT team should pick.
published: 2026-12-16
---
Most small companies start web filtering with DNS. You point the office router at a filtering DNS service, tick a few categories, and gambling sites stop loading. It is cheap, and it works on day one.

Then the team goes hybrid, and the cracks show.

## How DNS filtering works

Every time a browser opens a site, the device first asks a DNS server for the site's address. A filtering DNS service answers that question with a "blocked" page for domains in the categories you chose.

That is the whole trick. The filter only sees **which domain was looked up**, and only if the device asked *that* DNS server.

## How an endpoint agent works

An endpoint agent runs on the laptop itself. In Aavishield's case, the agent runs a local HTTPS proxy, so every web request passes through it before it leaves the device. The agent checks the domain and its category against a signed policy, then allows, blocks or records the request.

Because the decision happens on the device, it does not matter which network the laptop is on.

## Side by side

| | DNS filtering | Endpoint agent |
| --- | --- | --- |
| Setup | Change DNS on the router or device | Install an agent on each laptop |
| Works at home and on hotspots | Only if DNS is forced on the device | Yes, policy travels with the laptop |
| Easy to bypass | Change DNS, use DNS over HTTPS, or use a VPN | Bypass apps and VPN clients can be blocked too |
| Sees which person and device | Usually only an IP address | Employee and device on every event |
| Category and custom lists | Yes | Yes |
| Also checks the device itself | No | Can check encryption, firewall, patches, antivirus |

## Where DNS filtering breaks

**Remote work.** A filter on the office router does nothing for a laptop on home Wi-Fi. You can set DNS on each device instead, but then any user with admin rights can change it back.

**Encrypted DNS.** Modern browsers can send DNS over HTTPS straight to their own provider, skipping your filter without anyone touching a setting.

**VPNs.** A personal VPN sends DNS through the tunnel too. We wrote about this in [why personal VPNs quietly break your web filtering](/blog/personal-vpns-bypass-web-filtering).

**No context.** When something bad is blocked, a DNS log tells you an IP address. On a shared office network that is not a person.

## When DNS filtering is enough

DNS filtering is a reasonable choice when:

- everyone works from one office, on company Wi-Fi
- users do not have admin rights on their laptops
- you only need to block obvious categories, and do not need a per-person audit trail

For guest Wi-Fi, it is often the right tool.

## When you need an agent

You need enforcement on the device when laptops leave the building, when people can install software, or when you have to show an auditor who tried to reach what. That is also when you usually want the other things an agent can do: [block VPN clients](/platform/vpn-control), [stop specific applications](/platform/application-control) and [check device posture](/platform/device-posture).

## The short answer

DNS filtering is a good lock on the office door. An endpoint agent is a lock on every laptop. For a remote or hybrid team, the laptop is where the policy has to live.

If you want to see what device-level filtering looks like, the [web gateway page](/platform/web-gateway) shows the categories and the request log, and every plan starts with a [free 30-day pilot](/pricing).
