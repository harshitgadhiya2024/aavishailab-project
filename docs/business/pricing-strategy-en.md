# Aavishield Pricing Strategy and Cost-to-Serve

*Prepared 1 October 2026; updated the same day after the AI model migration (Gemini 2.5 → Mistral Small 4). Model: `scripts/business/pricing_model.py` (run it to regenerate every table). Hinglish version: `pricing-strategy-hinglish.md`.*

---

## 1. Executive summary

**The decision in one paragraph.** Price Aavishield **per protected employee (user), per month, billed annually**, with each user covering up to 3 devices. Sell three plans: **Essentials $4**, **Business $9**, **Enterprise $14** (USD list). In India, the same plans are **₹149 / ₹349 / ₹549** + GST. Discount by volume in fixed bands (0% → 45%), never deeper than 45% without CEO sign-off. At every scale from 100 to 1,000,000 employees, infrastructure costs **$0.13–$0.88 per employee per month**, so infra gross margin stays at **90–98%**. Fully loaded with SRE, support and compliance, margin is **83–95%** from 10,000 employees on (lower around 1,000 employees, when SOC 2 is the dominant cost). *(Cost and margin figures need recalculation without upload scanning; see section 5.)*

**Why this works for us when it doesn't for Zscaler or Netskope.** Our policy runs **on the device**. We do not run points of presence (POPs) that every byte of customer traffic flows through. We receive only control traffic and security events: kilobytes per device, not gigabytes. That is the structural cost advantage to protect, and it is why we can undercut SSE vendors by 40–70% and still earn better margins than they do.

**Four engineering decisions with real money attached** (section 7):
1. **Done (1 Oct 2026): the AI assistant moved off Gemini 2.5** (retiring 16 Oct) to **Mistral Small 4** via OpenRouter, with retries and a fallback model chain; KIE.ai removed.
2. **Rules polling every 10 seconds becomes a 60-second ETag/long-poll.** This cuts API load by 3x at scale.
3. **Screenshots switch from lossless to lossy WebP** (417 KB → ~70 KB). This cuts screenshot storage by 6x.
4. **Security events move to a columnar store** (ClickHouse) from 10,000 employees on, with Postgres kept for configuration.

Together, decisions 2–3 cut infra cost from 10,000 employees on *(saving needs recalculation without upload scanning; see section 5.4)*.

**What the cheaper AI changes in the plans (section 4.2):** list prices stay the same, because they are anchored to the market, not to our cost. The **AI assistant** comes to Essentials.

---

## 2. What we sell, and why our costs look different

Aavishield is one agent (Rust, macOS/Windows/Linux) that enforces these controls on the device and reports to one console:

| Control | Where the work happens | What reaches our cloud |
|---|---|---|
| Web gateway (categories, domains) | On the device (local HTTPS proxy) | Policy pulls; blocked events only |
| VPN / proxy blocking | On the device | Blocked attempts |
| Application control | On the device | Inventory (hourly) and blocked launches |
| Malware download scanning | Streamed to our scanning service | The file stream, then a verdict |
| Device posture | On the device | Posture report |
| Activity monitoring | On the device | Screenshots + activity (opt-in seats only) |

**What drives our cost, in order:**
1. **Managed PostgreSQL** across regions.
2. **Compute** for the API and malware scanning.
3. **CDN/edge** (Cloudflare) and **object storage** (Cloudflare R2: screenshots, backups, agent packages, zero egress fees).

**Measured in production today:**
- One Oracle Cloud Ampere A1 VM (4 OCPU, 24 GB, Mumbai) runs the whole stack. Postgres is 125 MB.
- Events stored: 3.7 per device per day (only blocked/alerted; allowed traffic is never stored).
- Screenshot size: 417 KB average (lossless WebP).
- AI (since 1 Oct 2026): `mistralai/mistral-small-2603` for the AI assistant. OpenRouter only, with 3 retries per model, then the next model. Providers that retain prompts are excluded.

---

## 3. Competitor landscape (17 vendors)

Prices are per user (or per device where noted), USD, list or typical street price. Most enterprise vendors publish no list price. Those figures come from procurement data (Vendr), government price lists (G-Cloud, GSA) and analyst write-ups, and are marked *est.*

### 3.1 SSE / secure web gateway (cloud proxy) — they run POPs

| # | Vendor | Price per user / month | Model | Notes |
|---|---|---|---|---|
| 1 | **Zscaler Internet Access** | $6–$27 (*est.*, $72–$325/yr) | Per user, quote only | Market leader; 35%+ price rises on some SKUs in 2025. |
| 2 | **Netskope** | $4–$8 base, $9–$14 mid, $15+ full (*est.*) | Per user, quote | Median contract ~$96k/yr. |
| 3 | **Cisco Umbrella** | DNS $2.5–$3.3; SIG Essentials $5–$7.5 (*est.*) | Per user, reseller | Enterprise all-in $80–$150/user/yr. |
| 4 | **Cloudflare Zero Trust** | $7 (free ≤ 50 users) | Per user, public | SWG + ZTNA; RBI +$10. |
| 5 | **Palo Alto Prisma Access** | $5–$12.5 list; $3–$7.5 discounted (*est.*) | Per user / per Mbps | Full SASE, heavy enterprise motion. |
| 6 | **Check Point Harmony SASE** (Perimeter 81) | $10 / $15 / $20 | Per user, public | + $50/month per gateway. |
| 7 | **NordLayer** | $8 / $11 / $14 (annual) | Per user, public | VPN-led; 5-user minimum; dedicated IP +$40/month. |
| 8 | **dope.security** | $5 ($60/device/yr) | Per device, public | **Closest architecture to ours** (on-device SWG). No monitoring. |

### 3.2 DNS / web filtering for SMB

| # | Vendor | Price per user / month | Notes |
|---|---|---|---|
| 9 | **DNSFilter** | $2.10 Pro / $2.70 Enterprise (annual) | DNS only, no TLS inspection. |
| 10 | **CurrentWare** | BrowseControl $6; full suite $12–$20 | Web filter + monitoring + USB; on-prem roots. |

### 3.3 Employee monitoring / productivity

| # | Vendor | Price per user / month | Notes |
|---|---|---|---|
| 11 | **Teramind** | $15 Starter / $30 UAM | Monitoring; 5-seat minimum. |
| 12 | **Veriato** | $15 UAM (annual) | Insider risk, monitoring. |
| 13 | **ActivTrak** | $10 / $15 / $19; screenshots +$2 | Productivity analytics; 5-user minimum. |
| 14 | **Hubstaff** | $4.99 / $7.50 / $10 / $25 (annual) | Time tracking + screenshots. |
| 15 | **Controlio** | $6.67 / $9.99 | Monitoring. |
| 16 | **Kickidler** | ~$1.8–$4 | Monitoring, low-cost. |

### 3.4 India

| # | Vendor | Price | Notes |
|---|---|---|---|
| 17 | **Seqrite (Quick Heal) Endpoint Security Total** | ₹850 per user per **year** + GST (≈ ₹71/month) | Antivirus-first with web filtering; the local price anchor. |

### 3.5 What the market tells us

- **To replace what Aavishield does, a buyer stacks 2–3 products.** For example, Cloudflare $7 + ActivTrak $15 = **$22 per user per month**. Our Enterprise at $14 sells at **about a third below that stack**.
- **The SWG-only floor is ~$2–$7** (DNSFilter, Umbrella DNS, dope, Cloudflare). Essentials at $4 sits in that band but includes posture, app control and VPN control the DNS tools lack.
- **Enterprise buyers expect 30–60% off list.** Our bands go to 45%, and the floor still earns >75% margin.
- **India is extremely price sensitive** (Seqrite ≈ ₹71/user/month). We price at ~2x Seqrite for a far broader product, not at US parity.

---

## 4. Pricing decisions

### 4.1 Unit: per employee (user), not per device — decided

| Option | For | Against | Decision |
|---|---|---|---|
| **Per user** | Matches how buyers budget (HR headcount); one price covers laptop + desktop; standard in SSE | Shared/kiosk machines need a rule | **Chosen** |
| Per device | Simple to meter (we count enrolled devices) | Punishes multi-device employees; harder to forecast | Offer only as a **device license** for shared/kiosk/lab machines at **60% of the user price** |
| Usage-based (GB / scans) | Tracks cost | Unpredictable bills; security buyers hate it | Rejected |

**Rule:** 1 user license = 1 named employee, up to 3 enrolled devices. Billing counts the **peak number of active users in the billing month**, not every invited user. Over-deployment beyond the purchased count gets a 10% grace, then is trued up quarterly at the contract rate.

### 4.2 Plans and what is in them

| | **Essentials** | **Business** (most chosen) | **Enterprise** |
|---|---|---|---|
| **USD list** (per user / month, annual) | **$4** | **$9** | **$14** |
| **India list** (+ GST) | **₹149** | **₹349** | **₹549** |
| Web gateway + 27 categories + URL checker | ✓ | ✓ | ✓ |
| VPN / proxy blocking | ✓ | ✓ | ✓ |
| Malware download scanning + threat intel | ✓ | ✓ | ✓ |
| Device posture + compliance report | ✓ | ✓ | ✓ |
| AI assistant for admins (ask the console in plain language) | ✓ **new** | ✓ | ✓ |
| Application control + inventory | — | ✓ | ✓ |
| Per-team policies, access requests | — | ✓ | ✓ |
| Activity monitoring + screenshots | — | add-on $4 | ✓ |
| Event retention | 30 days | 90 days | 12 months |
| SSO/SCIM, audit export, custom block page | — | — | ✓ |
| Data residency (IN / EU / US) | — | — | ✓ |
| Support | Email | Email + chat | Priority SLA, named CSM ≥ 1,000 users |

**AI assistant cost:** admin questions cost us ~$0.01 per user per month (<1% of list price).

**Price decision: keep $4 / $9 / $14 (₹149 / ₹349 / ₹549).** We considered cutting Business to $8. We rejected it: buyers compare features more than a $1 difference. The margin gain (+1–2 pts) also helps fund SOC 2 earlier.

**Add-ons:**
- Activity monitoring for Business seats: $4 (₹149). Charged only on monitored seats.
- Extended retention: 2 years for +$1.
- Premium 24×7 support: +15% of contract.
- Device license (shared machines): 60% of the plan price.

### 4.3 Volume bands (applied to the whole order, not tiered)

| Users | Discount | Business price per user |
|---|---|---|
| 10–249 | 0% | $9.00 |
| 250–999 | 10% | $8.10 |
| 1,000–4,999 | 20% | $7.20 |
| 5,000–24,999 | 30% | $6.30 |
| 25,000–99,999 | 38% | $5.58 |
| 100,000+ | 45% (floor) | $4.95 |

**Extra levers:**
- Multi-year prepay: 2 years −5%, 3 years −10%.
- Monthly billing: +20% (annual is the default).
- Hard floor: **no deal below 50% off list** without CEO approval. At 50% off, Business is $4.50, which is still ~4x the all-in cost to serve from 10,000 employees on ($1.14; needs recalculation without upload scanning).

### 4.4 What one customer pays (annual billing)

**USD per month for the whole company:**

| Company size | Discount | Essentials | Business | Enterprise | Business per user |
|---|---|---|---|---|---|
| 100 | 0% | $400 | $900 | $1,400 | $9.00 |
| 1,000 | 20% | $3,200 | $7,200 | $11,200 | $7.20 |
| 10,000 | 30% | $28,000 | $63,000 | $98,000 | $6.30 |
| 100,000 | 45% | $220,000 | $495,000 | $770,000 | $4.95 |
| 500,000 | 45% | $1,100,000 | $2,475,000 | $3,850,000 | $4.95 |
| 1,000,000 | 45% | $2,200,000 | $4,950,000 | $7,700,000 | $4.95 |

**India, INR per month + 18% GST:**

| Company size | Discount | Essentials | Business | Enterprise |
|---|---|---|---|---|
| 100 | 0% | ₹14,900 | ₹34,900 | ₹54,900 |
| 1,000 | 20% | ₹1,19,200 | ₹2,79,200 | ₹4,39,200 |
| 10,000 | 30% | ₹10,43,000 | ₹24,43,000 | ₹38,43,000 |
| 100,000 | 45% | ₹81,95,000 | ₹1,91,95,000 | ₹3,01,95,000 |
| 500,000 | 45% | ₹4,09,75,000 | ₹9,59,75,000 | ₹15,09,75,000 |
| 1,000,000 | 45% | ₹8,19,50,000 | ₹19,19,50,000 | ₹30,19,50,000 |

*In practice, 100k+ deals are negotiated individually. The table is the ceiling before negotiation.*

### 4.5 International pricing

| Region | Currency | Price level vs USD list | Why |
|---|---|---|---|
| US, Canada, UK, EU, Australia, Gulf | USD (EUR/GBP shown at fixed rates) | 100% | Benchmark market |
| India | INR | ~45% (₹349 ≈ $4.15 for Business) | Price-sensitive; Seqrite anchor ≈ ₹71 |
| SE Asia, LATAM, Africa | USD | 70% | PPP-adjusted, via partners |

- **Billing:** Razorpay for INR; Stripe/Paddle for USD/EUR (Paddle as merchant of record removes global VAT/sales-tax filing). Budget ~2.5% for payment fees.
- **Partners:** MSPs/resellers get **20% margin** (30% for certified partners), on the same list, so prices stay consistent.

### 4.6 Trials and sales motion

| Customer size | Motion |
|---|---|
| ≤ 250 users | Self-serve 14-day trial, card at checkout, monthly or annual |
| 250–5,000 users | Sales-assisted 30-day pilot on up to 25 devices, then annual contract |
| 5,000+ users | Enterprise: security review, pilot, procurement. Expect 3–6 month cycles. |

- **Minimum:** 10 users ($40/month on Essentials).
- **Free tier:** none. A 14-day trial is enough, and a free tier for a monitoring product attracts misuse.

---

## 5. Cost to serve at each scale

### 5.1 Key assumptions (all in the model)

| Assumption | Value | Basis |
|---|---|---|
| Devices per employee | 1.2 | Laptop + occasional second machine |
| Peak share online | 60% (one region), 45% (global, 100k+) | Office hours across time zones |
| API requests per online device | 0.135/s today → **0.043/s optimized** | Agent: rules 10s, heartbeat 60s, mitm 300s, lookups, events |
| Scanning CPU per employee per workday | 9 CPU-seconds *(needs recalculation without upload scanning)* | Malware download scans |
| AI prices | $0.15 / $0.60 per M tokens; 5% of calls at $0.25 / $1.50 (fallback) | Mistral Small 4 list on OpenRouter; Gemini 3.1 Flash-Lite as the dearest fallback |
| Seats with screenshots | 25% | Enterprise + add-on |
| Screenshots | 120/day; 417 KB today → **70 KB optimized**; 90-day retention | Measured in production |
| Stored events | 30 per device per day, 12-month retention, ~50 B compressed | Blocked/alerted only |
| Compute | OCI Ampere A1: $7.30/OCPU-month + $1.10/GB-month | OCI list price |
| Managed Postgres | AWS RDS Multi-AZ list (conservative proxy) | RDS list price |
| Object storage | Cloudflare R2: $0.015/GB-month, $4.50/M writes, $0 egress | R2 list price |

### 5.2 Architecture by scale

| Employees | Stack | Regions |
|---|---|---|
| **100** | Today's setup: 1 VM (4 OCPU/24 GB) runs everything with Docker Compose; Postgres on the VM with nightly off-site backups; Cloudflare Tunnel; R2 | 1 (Mumbai) |
| **1,000** | 1 bigger VM (or 2 for HA) + **managed Postgres** (small, Multi-AZ); Redis on VM | 1 |
| **10,000** | **Kubernetes** (OKE, 3+ nodes, autoscaling); managed Postgres HA; Redis HA; **ClickHouse** for events; Cloudflare Business | 1 |
| **100,000** | K8s multi-AZ in **2 regions** (India + EU or US) for data residency; Postgres HA + read replica per region; ClickHouse cluster; Cloudflare Enterprise; 24×7 on-call | 2 |
| **500,000** | **3 regions** (IN, EU, US); per-region cells; regional scanning pools | 3 |
| **1,000,000** | **4 regions** (+ Middle East or APAC); cell-based architecture (each cell ~100k employees) so failures stay local | 4 |

**On "POPs": we don't need traffic POPs.** Zscaler/Netskope need 150+ data centres because every web request goes through them. Ours never does: the device enforces policy and fetches the web directly. "Regions" for us means **API + data-residency endpoints**, a far smaller and cheaper footprint. Cloudflare's edge (300+ cities) terminates TLS close to every device for free.

### 5.3 Monthly infra cost (optimized architecture)

| Employees | Devices | Regions | Compute | K8s | Postgres | Events DB | Object storage | AI | Network + CDN | Observability | **Infra total** | **Per employee** |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | 120 | 1 | $55 | $0 | $15 | $0 | $0.80 | $11 | $0 | $6 | **$88** | **$0.88** |
| 1,000 | 1,200 | 1 | $122 | $0 | $106 | $0 | $7 | $111 | $20 | $12 | **$379** | **$0.38** |
| 10,000 | 12,000 | 1 | $275 | $74 | $372 | $129 | $58 | $1,110 | $250 | $140 | **$2,431** | **$0.24** |
| 100,000 | 120,000 | 2 | $1,515 | $149 | $2,278 | $391 | $550 | $11,101 | $3,000 | $391 | **$19,415** | **$0.19** |
| 500,000 | 600,000 | 3 | $6,186 | $223 | $7,109 | $801 | $2,667 | $39,904 | $6,176 | $999 | **$64,184** | **$0.13** |
| 1,000,000 | 1,200,000 | 4 | $12,038 | $298 | $18,589 | $1,217 | $5,421 | $79,807 | $10,438 | $1,726 | **$129,753** | **$0.13** |

***Needs recalculation without upload scanning:** the AI and Compute columns (and so the totals and per-employee figures) were computed when AI inspected uploads on most seats and the scanning service inspected upload bodies. Only the admin AI assistant now uses AI. Re-run `scripts/business/pricing_model.py` before quoting these figures; this applies to every table in section 5 and section 6 that uses them.*

### 5.4 Today's architecture vs optimized

| Employees | Today's design | Optimized | Saving | API requests/s (today → optimized) | Screenshot storage TB (today → optimized) |
|---|---|---|---|---|---|
| 100 | $101 | $88 | 13% | 10 → 3 | 0.1 → 0.0 |
| 1,000 | $512 | $379 | 26% | 97 → 31 | 0.8 → 0.1 |
| 10,000 | $3,758 | $2,431 | 35% | 972 → 312 | 8.3 → 1.4 |
| 100,000 | $32,735 | $19,415 | 41% | 7,290 → 2,340 | 82.6 → 13.9 |
| 500,000 | $146,552 | $64,184 | 56% | 36,450 → 11,700 | 412.8 → 69.3 |
| 1,000,000 | $294,488 | $129,753 | 56% | 72,900 → 23,400 | 825.7 → 138.6 |

*Cost and saving columns need recalculation without upload scanning (they include the former AI pre-filter saving).*

### 5.5 All-in cost (infra + people + compliance)

| Employees | Infra | SRE + support | Compliance (SOC 2, ISO 27001, pen tests; amortised) | **All-in per month** | **All-in per employee** |
|---|---|---|---|---|---|
| 100 | $88 | $0 (founders) | $0 | **$88** | **$0.88** |
| 1,000 | $379 | $650 | $2,500 | **$3,529** | **$3.53** |
| 10,000 | $2,431 | $5,000 | $4,000 | **$11,431** | **$1.14** |
| 100,000 | $19,415 | $16,500 | $6,000 | **$41,915** | **$0.42** |
| 500,000 | $64,184 | $39,000 | $8,000 | **$111,184** | **$0.22** |
| 1,000,000 | $129,753 | $58,000 | $10,000 | **$197,753** | **$0.20** |

*People are India-based fully loaded costs: SRE $3,500/month, support $1,500/month. Sales, marketing and R&D are not cost-to-serve and are excluded.*

### 5.6 Revenue and margin

Blended across plans (mix shifts toward Enterprise as customers grow) and after typical volume discounts:

| Employees | Blended ARPU (per user / month) | MRR | ARR | Infra margin | All-in margin (incl. people, compliance, 2.5% payment fees) |
|---|---|---|---|---|---|
| 100 | $8.50 | $850 | $10,200 | 90% | 87% |
| 1,000 | $8.50 | $8,500 | $102,000 | 96% | 56% |
| 10,000 | $7.88 | $78,750 | $945,000 | 97% | 83% |
| 100,000 | $8.10 | $810,000 | $9.72M | 98% | 92% |
| 500,000 | $7.60 | $3.8M | $45.6M | 98% | 95% |
| 1,000,000 | $7.80 | $7.8M | $93.6M | 98% | 95% |

**The 1,000-employee dip is intentional and temporary.** SOC 2 Type II and an ISO 27001 programme cost the same whether we have 1,000 or 100,000 users. They are what unlock enterprise deals, so we pay for them early.

### 5.7 Sensitivity: what if we are wrong

| Scenario | 10k employees | 100k | 1M | Margin effect |
|---|---|---|---|---|
| Base | $2,431 | $19,415 | $129,753 | — |
| Screenshots on 50% of seats (not 25%) | $2,481 | $19,919 | $134,802 | ~0 |
| Run on AWS instead of OCI | $3,037 | $22,274 | $154,013 | ~0 to −10 pts at 100 users |

*All rows need recalculation without upload scanning.*

**Conclusion:** pricing is safe; neither screenshot volume nor the choice of cloud moves margin meaningfully.

---

## 6. Answering the brief directly

> *"100, 1,000, 10K, 100K, 500K, 1,000K employees: what price, what cost?"*

| Employees | What a customer of this size pays (Business, USD/month) | Our infra cost at this platform size (per month) | Our all-in cost per employee |
|---|---|---|---|
| 100 | $900 | $88 | $0.88 |
| 1,000 | $7,200 | $379 | $3.53 (SOC 2 year) |
| 10,000 | $63,000 | $2,431 | $1.14 |
| 100,000 | $495,000 | $19,415 | $0.42 |
| 500,000 | $2,475,000 | $64,184 | $0.22 |
| 1,000,000 | $4,950,000 | $129,753 | $0.20 |

*Cost columns need recalculation without upload scanning (see the note under section 5.3).*

---

## 7. Engineering decisions this requires (CTO)

| # | Decision | Why | When | Effect |
|---|---|---|---|---|
| 1 | **Done 1 Oct 2026: AI assistant moved off Gemini 2.5 to Mistral Small 4** (with a fallback model chain). KIE.ai removed; OpenRouter calls retried 3x with backoff, then the next model | Gemini 2.5 retires **16 Oct 2026**; Mistral Small 4 won our eval on accuracy, speed and price | **Shipped** | Off a retiring model; one AI provider |
| 2 | **Rules: 10s polling → ETag + long-poll (60s), server push for urgent changes** | 1M employees × 10s polling ≈ 73k req/s for data that rarely changes | Before 10k | 3x less API load |
| 3 | **Screenshots: lossy WebP (q≈60, ≤1600 px)** | 417 KB → ~70 KB; still readable | Next agent release | 6x less screenshot storage and upload bandwidth |
| 4 | **Events → ClickHouse** (Postgres keeps config, users, devices) | Event tables grow without bound; columnar is ~8x smaller and faster for reports | At 10k | Keeps Postgres small and fast |
| 5 | **Kubernetes (OKE) + infrastructure as code** (Terraform/Helm); same Helm chart for every region | Repeatable regions, autoscaling, zero-downtime deploys | Between 1k and 10k | Prerequisite for multi-region |
| 6 | **Data residency regions**: IN first, then EU (GDPR), then US | Enterprise and EU buyers require it; per-region cells | 2nd region at ~50–100k or first EU enterprise deal | Unlocks EU/US enterprise |
| 7 | **Backups and DR**: PITR on Postgres, daily ClickHouse snapshots to R2 in another region, quarterly restore drills | A security product cannot lose evidence | From 1k | RPO ≤ 15 min, RTO ≤ 4 h |
| 8 | **Compliance**: SOC 2 Type II, ISO 27001, DPDP Act and GDPR DPA, annual pen test | Enterprise procurement gate | Start at ~1k, certify by ~10k | Unlocks deals > $50k |
| 9 | **Stay on OCI for compute; Cloudflare edge; R2 for objects** | OCI A1 is ~2–3x cheaper than AWS for this workload; R2 has zero egress | Ongoing | Keeps infra margin > 90% |

---

## 8. Risks

| Risk | Impact | Mitigation |
|---|---|---|
| AI model price or availability changes | Cost spikes or AI assistant outage | Retries + model fallback chain on OpenRouter, models switchable by config |
| Privacy law on monitoring (EU works councils, DPDP) | Monitoring add-on blocked | Opt-in per device, blur, retention controls, DPA templates, acceptable use policy (already published) |
| OCI regional capacity | Can't scale a region | Helm/Terraform portable to AWS/GCP; model shows AWS still ~96% infra margin at 100k |
| Discounting pressure | Margin erosion | Fixed bands; 45% floor; CEO approval beyond |

---

## 9. Roadmap by scale

| Milestone | Pricing / business | Engineering |
|---|---|---|
| **Now → 1,000 users** | Publish pricing page with the 3 upgraded plans; self-serve checkout (Razorpay + Paddle); 14-day trial | Decision 1 done; decision 3; managed Postgres; backups |
| **1k → 10k** | Start SOC 2 Type II; sales-assisted pilots; partner program | Kubernetes, ClickHouse, rules long-poll (decision 2), IaC |
| **10k → 100k** | ISO 27001; EU entity / DPA; first enterprise deals | 2nd region (EU or US), cell architecture, 24×7 on-call |
| **100k → 500k** | Enterprise pricing desk; MSP channel | 3rd region |
| **500k → 1M** | Global partners | 4th region; cost reviews per cell |

---

## 10. Decision log

| # | Decision | Chosen | Alternatives considered |
|---|---|---|---|
| D1 | Pricing unit | Per user (≤ 3 devices); device license at 60% for shared machines | Per device; usage-based |
| D2 | Plans | Essentials $4 / Business $9 / Enterprise $14 | 2 plans; à-la-carte modules (too complex to buy) |
| D3 | India | ₹149 / ₹349 / ₹549 + GST | USD parity (uncompetitive); Seqrite parity (unsustainable) |
| D4 | Discounts | 6 fixed bands, 45% floor, multi-year −5/−10% | Free negotiation (erodes price integrity) |
| D5 | Billing | Annual default, monthly +20% | Monthly default |
| D6 | Free tier | None; 14-day trial | Free ≤ 10 users (misuse risk for monitoring) |
| D7 | AI | Mistral Small 4 via OpenRouter with retries + fallback chain, for the AI assistant | Gemini 3.1 Flash-Lite as primary (1.7–2.5x dearer); Chinese-hosted models (data residency) |
| D10 | Use of the AI saving | Keep list prices; AI assistant in Essentials | Cut Business to $8; keep the saving as margin only |
| D8 | Infra | OCI compute + Cloudflare edge + R2 + managed Postgres + ClickHouse | All-AWS (2–3x compute cost) |
| D9 | Regions | IN → EU → US → 4th; no traffic POPs | Own POP network (unnecessary for on-device enforcement) |

---

## 11. Sources

**Competitor pricing**
- Zscaler: [Venn](https://www.venn.com/learn/zscaler-pricing/), [Vendr](https://www.vendr.com/marketplace/zscaler), [zerotrustcost](https://zerotrustcost.com/zscaler-pricing)
- Netskope: [Vendr](https://www.vendr.com/marketplace/netskope), [dope.security analysis](https://dope.security/post/netskope-pricing-2026), [zerotrustcost](https://zerotrustcost.com/netskope-pricing)
- Cisco Umbrella: [dope.security](https://dope.security/post/cisco-umbrella-pricing-2026), [Control D](https://controld.com/blog/cisco-umbrella-pricing/)
- Cloudflare Zero Trust: [costbench](https://costbench.com/software/business-vpn/cloudflare-zero-trust/), [zerotrustcost](https://zerotrustcost.com/cloudflare-zero-trust-pricing)
- Palo Alto Prisma Access: [zerotrustcost](https://zerotrustcost.com/prisma-access-pricing), [UnderDefense](https://underdefense.com/industry-pricings/palo-alto-networks-pricing-ultimate-guide-for-security-products/)
- Check Point Harmony SASE: [TrustRadius](https://www.trustradius.com/products/check-point-harmony-sase/pricing), [costbench](https://costbench.com/software/sase/perimeter81/)
- NordLayer: [costbench](https://costbench.com/software/business-vpn/nordlayer/), [security.org](https://www.security.org/vpn/nordlayer/)
- dope.security: [dope.security](https://dope.security/post/zscaler-alternative-real-pricing-comparison-2026)
- DNSFilter: [Control D](https://controld.com/blog/dnsfilter-pricing/), [G2](https://www.g2.com/products/dnsfilter/pricing)
- CurrentWare: [CurrentWare store](https://www.currentware.com/store/)
- Teramind: [checkthat.ai](https://checkthat.ai/brands/teramind/pricing), [SaaSworthy](https://www.saasworthy.com/product/teramind/pricing)
- Veriato: [veriato.com](https://veriato.com/veriato-pricing/), [SelectHub](https://www.selecthub.com/p/employee-monitoring-software/veriato/)
- ActivTrak: [Capterra](https://www.capterra.com/p/135366/ActivTrak/), [Business News Daily](https://www.businessnewsdaily.com/15128-activtrak-review.html)
- Hubstaff: [hubstaff.com](https://hubstaff.com/hubstaff-pricing-guide)
- Controlio: [controlio.net](https://controlio.net/prices.html)
- Kickidler: [G2](https://www.g2.com/products/kickidler/pricing)
- Seqrite: [Techjockey](https://www.techjockey.com/detail/seqrite-eps-for-business), [Cloudfy](https://cloudfysystems.com/security-cybersecurity/endpoint-security/seqrite-endpoint-security-editions-and-pricing/)

**Infrastructure prices**
- AI models: [OpenRouter Mistral Small 4](https://openrouter.ai/mistralai/mistral-small-2603), [OpenRouter Gemini 3.1 Flash-Lite](https://openrouter.ai/google/gemini-3.1-flash-lite), [OpenRouter Gemma 4 26B](https://openrouter.ai/google/gemma-4-26b-a4b-it); prices read from the OpenRouter models API, 1 Oct 2026. Gemini 2.5 retirement: [CloudZero](https://www.cloudzero.com/blog/gemini-pricing/) (16 Oct 2026)
- Model choice: internal eval on the production assistant prompts, 1 Oct 2026 (assistant tools 8/8 for Mistral Small 4)
- Cloudflare R2: [egresscost](https://egresscost.com/cloudflare/), [mecanik](https://mecanik.dev/en/posts/cloudflare-r2-pricing-explained-real-costs-vs-s3-and-backblaze/)
- OCI Ampere A1 and OKE: [Oracle](https://www.oracle.com/cloud/compute/arm/), [Oracle OKE pricing](https://www.oracle.com/cloud/cloud-native/kubernetes-engine/pricing/), [CloudZero](https://www.cloudzero.com/blog/oracle-cloud-pricing/)
- AWS RDS: [Vantage](https://instances.vantage.sh/aws/rds/db.r7g.2xlarge), [AWS](https://aws.amazon.com/rds/pricing/)

**Internal measurements**
- Production host spec, container footprint, database size: read on the production server, 1 Oct 2026.
- Event, screenshot and AI-assistant volumes: read-only queries on the production database, 1 Oct 2026.
- Agent intervals: `services/endpoint-agent/src/background.rs`.

*Third-party competitor figures are estimates where vendors do not publish prices, and are labelled* est. *Re-check before quoting a competitor's price to a customer.*
