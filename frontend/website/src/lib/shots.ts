// Real screenshots of the Aavishield console, captured with Playwright from a
// running build against a demo organisation ("Northwind Labs"). Every name,
// device and event in them is fictional demo data.

// `sidebar`: the screen has the console's left sidebar, which still carries
// the old logo and is cropped off when shown (see SIDEBAR_PX).
export type Shot = { src: string; alt: string; w: number; h: number; url: string; sidebar: boolean };

/** Source pixels from the left edge to just past the sidebar and its collapse button. */
export const SIDEBAR_PX = 512;

/** Share of the screenshot's width to crop off the left. */
export const sidebarShare = (shot: Shot) => (shot.sidebar ? SIDEBAR_PX / shot.w : 0);

const s = (file: string, alt: string, url: string, w = 2880, h = 1800, sidebar = true): Shot => ({ src: `/images/product/${file}`, alt, w, h, url, sidebar });

export const shots = {
  overview: s("overview-latest.jpg", "Aavishield security overview: devices online, employee coverage, incidents by control and items needing attention", "app.aavishield.com / dashboard"),
  overviewScroll: s("overview-scroll.jpg", "Incidents over time chart by control and the people with the most incidents in the Aavishield dashboard", "app.aavishield.com / dashboard"),
  overviewDark: s("overview-dark.jpg", "The Aavishield security overview in dark mode", "app.aavishield.com / dashboard"),
  webGateway: s("web-gateway.jpg", "Web gateway policies and blocked request counts in the Aavishield console", "app.aavishield.com / web-gateway"),
  webGatewayDark: s("web-gateway-dark.jpg", "Web gateway policies in dark mode", "app.aavishield.com / web-gateway"),
  urlChecker: s("url-checker-latest.jpg", "URL checker showing instagram.com/reels blocked by the Block distracting and risky sites category policy", "app.aavishield.com / web-gateway"),
  applications: s("applications-latest.jpg", "Application control by employee: each installed app with its category, risk level and Cut internet and Close app switches", "app.aavishield.com / applications"),
  applicationsByApp: s("applications-by-app.jpg", "Application control by app: every installed app with its risk level, how many people have it and a Block button, with NordVPN, uTorrent and AnyDesk flagged as high risk", "app.aavishield.com / applications"),
  categories: s("categories.jpg", "Policy categories such as AI tools, gambling and cloud storage with domain counts and risk", "app.aavishield.com / categories"),
  activity: s("activity-latest.jpg", "Security activity feed of blocked and alerted events across web gateway, applications, downloads and device posture", "app.aavishield.com / activity"),
  activityDark: s("activity-dark.jpg", "Security activity feed in dark mode", "app.aavishield.com / activity"),
  activityDownloads: s("activity-downloads.jpg", "Activity feed of malicious downloads blocked, with signature names and risk scores", "app.aavishield.com / activity"),
  activityPosture: s("activity-posture.jpg", "Activity feed of device posture alerts such as firewall off and OS updates pending", "app.aavishield.com / activity"),
  reports: s("reports.jpg", "Executive summary report with incidents over time and the employees with the most incidents", "app.aavishield.com / reports"),
  reportsDark: s("reports-dark.jpg", "Executive summary report in dark mode", "app.aavishield.com / reports"),
  reportsCompliance: s("reports-compliance.jpg", "Device compliance report listing each device, its owner and settings that are turned off", "app.aavishield.com / reports"),
  reportsRisk: s("reports-risk.jpg", "Employee risk report ranking employees by incidents", "app.aavishield.com / reports"),
  employees: s("employees.jpg", "Employee directory with department, title, status and import or export to CSV", "app.aavishield.com / employees"),
  teams: s("teams.jpg", "Teams list with member counts used to scope policies", "app.aavishield.com / teams"),
  screenshots: s("screenshots.jpg", "Activity monitoring: tracked and active time, activity timeline and periodic screenshots for one employee", "app.aavishield.com / screenshots"),
  screenshotsDark: s("screenshots-dark.jpg", "Activity monitoring timeline in dark mode", "app.aavishield.com / screenshots"),
  accessRequests: s("access-requests.jpg", "Access requests from employees asking to unblock a site, with their reason and approve or deny buttons", "app.aavishield.com / access-requests"),
  settings: s("settings.jpg", "Settings: password, two-factor, notifications, working hours, monitoring, block page, organisation security and data residency", "app.aavishield.com / settings"),
  ai: s("ai-assistant.jpg", "The Aavishield assistant answering questions about devices, alerts and reports from live data", "app.aavishield.com / dashboard"),
  devices: s("devices.jpg", "Device inventory with operating system, agent version, status, enforcement and posture score", "app.aavishield.com / devices"),
  login: s("login.jpg", "Aavishield company admin sign-in page", "app.aavishield.com / login", 2880, 1800, false),
  portalLogin: s("portal-login.jpg", "Aavishield employee portal sign-in page", "employee.aavishield.com / login", 2880, 1800, false),
  portalDownload: s("portal-download.jpg", "Employee portal download page with one-click installers for macOS, Windows and Linux", "employee.aavishield.com / download"),
} satisfies Record<string, Shot>;

export type ShotKey = keyof typeof shots;
