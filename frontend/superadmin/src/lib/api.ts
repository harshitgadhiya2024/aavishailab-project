import axios, { AxiosInstance, AxiosError } from "axios";
import { getSession, signOut } from "next-auth/react";

const API_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:6000";

// One session lookup serves a whole burst of requests. getSession() is a
// round trip to /api/auth/session, and the interceptor used to make one per
// API call: a page firing 7 calls queued 7 lookups, which the server answered
// one after another, so the page's own data only started loading ~1.5s in
// (and ~12s when the session endpoint was slow). The cached token can be at
// most SESSION_TTL_MS stale; a 401 forces a fresh lookup and retries once.
const SESSION_TTL_MS = 30_000;
let sessionCache: { at: number; promise: ReturnType<typeof getSession> } | null = null;

export function cachedSession(force = false): ReturnType<typeof getSession> {
  const now = Date.now();
  if (!force && sessionCache && now - sessionCache.at < SESSION_TTL_MS) return sessionCache.promise;
  const promise = getSession();
  sessionCache = { at: now, promise };
  const drop = () => { if (sessionCache?.promise === promise) sessionCache = null; };
  // Never keep a failed or signed-out answer: the next call asks again.
  promise.then((s) => { if (!s) drop(); }, drop);
  return promise;
}

/** Forget the cached session, after signing in without a page reload. */
export function resetSessionCache() {
  sessionCache = null;
}

export function createApiClient(token?: string): AxiosInstance {
  const client = axios.create({
    baseURL: `${API_URL}/api/v1`,
    headers: {
      "Content-Type": "application/json",
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
    },
    timeout: 30000,
  });

  // Auto-attach token from session
  client.interceptors.request.use(async (config) => {
    if (!config.headers.Authorization) {
      const session = await cachedSession();
      if (session?.accessToken) {
        config.headers.Authorization = `Bearer ${session.accessToken}`;
      }
    }
    return config;
  });

  // Handle 401 → retry once after session refresh, then sign out
  client.interceptors.response.use(
    (res) => res,
    async (error: AxiosError) => {
      const originalRequest = error.config as (typeof error.config & { _retry?: boolean });
      if (error.response?.status === 401 && originalRequest && !originalRequest._retry) {
        originalRequest._retry = true;
        const session = await cachedSession(true);
        if (session?.accessToken && !session.error) {
          originalRequest.headers.Authorization = `Bearer ${session.accessToken}`;
          return client(originalRequest);
        }
        await signOut({ callbackUrl: "/login" });
      }
      return Promise.reject(error);
    }
  );

  return client;
}

export const api = createApiClient();

// ─── API helpers ─────────────────────────────────────────────────────────────

export const authApi = {
  login: (email: string, password: string) =>
    api.post("/auth/login", { email, password, panel: "superadmin" }),
  refresh: (refreshToken: string) =>
    api.post("/auth/refresh", { refresh_token: refreshToken }),
  logout: (refreshToken?: string) =>
    api.post("/auth/logout", { refresh_token: refreshToken }),
  me: () => api.get("/auth/me"),
  changePassword: (data: { current_password: string; new_password: string }) =>
    api.post("/auth/change-password", data),
  updateProfile: (data: { first_name?: string; last_name?: string }) =>
    api.put("/auth/profile", data),
};

export const otpApi = {
  resendLogin: (otpToken: string) =>
    api.post("/auth/otp/resend", { otp_token: otpToken }),
};

export const orgApi = {
  list: (params?: Record<string, any>) =>
    api.get("/superadmin/organizations", { params }),
  get: (id: string) => api.get(`/superadmin/organizations/${id}`),
  create: (data: any) => api.post("/superadmin/organizations", data),
  update: (id: string, data: any) => api.put(`/superadmin/organizations/${id}`, data),
  delete: (id: string) => api.delete(`/superadmin/organizations/${id}`),
  stats: () => api.get("/superadmin/stats"),
  export: (id: string) => api.get(`/superadmin/organizations/${id}/export`),
  purge: (id: string, confirm: string) => api.post(`/superadmin/organizations/${id}/purge`, { confirm }),
  impersonate: (id: string, userId?: string) =>
    api.post(`/superadmin/organizations/${id}/impersonate`, { user_id: userId }),
};

/** Everything the Command Center shows, in one call (cached ~30s server-side). */
export const overviewApi = {
  get: (fresh = false) => api.get("/superadmin/overview", { params: fresh ? { fresh: 1 } : undefined }),
};

export const seatAlertApi = {
  list: () => api.get("/superadmin/seat-alerts"),
};

export const billingApi = {
  listForOrg: (orgId: string) => api.get(`/superadmin/organizations/${orgId}/billing`),
  create: (orgId: string, data: any) => api.post(`/superadmin/organizations/${orgId}/billing`, data),
  list: (params?: Record<string, any>) => api.get("/superadmin/billing", { params }),
  refresh: (id: string) => api.post(`/superadmin/billing/${id}/refresh`),
  cancel: (id: string) => api.delete(`/superadmin/billing/${id}`),
};

export const pricingApi = {
  get: () => api.get("/superadmin/pricing"),
  updatePlan: (key: string, data: any) => api.put(`/superadmin/pricing/plans/${key}`, data),
  updateSettings: (data: any) => api.put("/superadmin/pricing/settings", data),
};

export const blocklistApi = {
  list: () => api.get("/superadmin/blocklist"),
  create: (data: any) => api.post("/superadmin/blocklist", data),
  toggle: (id: string) => api.patch(`/superadmin/blocklist/${id}`),
  delete: (id: string) => api.delete(`/superadmin/blocklist/${id}`),
  feedStatus: () => api.get("/superadmin/threat-feeds"),
};

export const announcementApi = {
  list: () => api.get("/superadmin/announcements"),
  create: (data: any) => api.post("/superadmin/announcements", data),
  update: (id: string, data: any) => api.patch(`/superadmin/announcements/${id}`, data),
  delete: (id: string) => api.delete(`/superadmin/announcements/${id}`),
};

export const contentApi = {
  list: (params?: Record<string, any>) => api.get("/superadmin/content", { params }),
  get: (id: string) => api.get(`/superadmin/content/${id}`),
  create: (data: any) => api.post("/superadmin/content", data),
  update: (id: string, data: any) => api.patch(`/superadmin/content/${id}`, data),
  delete: (id: string) => api.delete(`/superadmin/content/${id}`),
};

export const demoRequestApi = {
  list: (params?: Record<string, any>) => api.get("/superadmin/demo-requests", { params }),
  update: (id: string, data: { status?: string; notes?: string }) => api.patch(`/superadmin/demo-requests/${id}`, data),
};

export const waitlistApi = {
  list: (params?: Record<string, any>) => api.get("/superadmin/waitlist", { params }),
  update: (id: string, data: { status?: string; notes?: string }) => api.patch(`/superadmin/waitlist/${id}`, data),
  remove: (id: string) => api.delete(`/superadmin/waitlist/${id}`),
  // CSV of the filtered list, fetched with the session token and saved by the page.
  exportCsv: (params?: Record<string, any>) => api.get("/superadmin/waitlist/export", { params, responseType: "blob" }),
};

export const featureFlagApi = {
  list: () => api.get("/superadmin/feature-flags"),
  create: (data: any) => api.post("/superadmin/feature-flags", data),
  update: (id: string, data: any) => api.patch(`/superadmin/feature-flags/${id}`, data),
  delete: (id: string) => api.delete(`/superadmin/feature-flags/${id}`),
  enableForOrg: (id: string, orgId: string) => api.put(`/superadmin/feature-flags/${id}/orgs/${orgId}`),
  disableForOrg: (id: string, orgId: string) => api.delete(`/superadmin/feature-flags/${id}/orgs/${orgId}`),
};

export const revenueApi = {
  get: () => api.get("/superadmin/revenue-analytics"),
};

export const superAdminTicketApi = {
  list: (params?: Record<string, any>) => api.get("/superadmin/tickets", { params }),
  get: (id: string) => api.get(`/superadmin/tickets/${id}`),
  create: (data: any) => api.post("/superadmin/tickets", data),
  update: (id: string, data: { status?: string; priority?: string; assigned_to_id?: string }) => api.patch(`/superadmin/tickets/${id}`, data),
  /** FormData: body, internal ("true"), status (optional), files[] */
  reply: (id: string, form: FormData) =>
    api.post(`/superadmin/tickets/${id}/messages`, form, { headers: { "Content-Type": "multipart/form-data" }, timeout: 120000 }),
  attachment: (id: string, aid: string) => api.get(`/superadmin/tickets/${id}/attachments/${aid}`),
};

export const agentPackageApi = {
  manifest: () => api.get("/superadmin/agent-packages"),
  history: () => api.get("/superadmin/agent-packages/history"),
  upload: (platform: string, version: string, file: File) => {
    const form = new FormData();
    form.append("platform", platform);
    form.append("version", version);
    form.append("file", file);
    return api.post("/superadmin/agent-packages", form, {
      headers: { "Content-Type": "multipart/form-data" },
    });
  },
  rollback: (platform: string, filename: string) =>
    api.post("/superadmin/agent-packages/rollback", { platform, filename }),
  triggerBuild: (platform: string, version: string, ref?: string) =>
    api.post("/superadmin/agent-packages/trigger-build", { platform, version, ref }),
  buildStatus: () => api.get("/superadmin/agent-packages/build-status"),
};

export type AppCatalogInput = {
  name: string;
  vendor?: string;
  category?: string;
  description?: string;
  risk_level?: number;
  process_names?: string[];
  bundle_ids?: string[];
  path_patterns?: string[];
  domains?: string[];
};

export const auditApi = {
  list: (params?: Record<string, any>) =>
    api.get("/superadmin/audit-log", { params }),
};

export const healthApi = {
  get: () => api.get("/superadmin/system-health"),
};

export const settingsApi = {
  get: () => api.get("/superadmin/settings"),
  update: (key: string, value: Record<string, any>) =>
    api.put(`/superadmin/settings/${key}`, value),
};

export type SuperAdminLevel = "full" | "support";

export const teamApi = {
  list: () => api.get("/superadmin/team"),
  invite: (data: { email: string; first_name?: string; last_name?: string; level: SuperAdminLevel }) =>
    api.post("/superadmin/team", data),
  update: (id: string, data: { level?: SuperAdminLevel; status?: string }) =>
    api.patch(`/superadmin/team/${id}`, data),
  remove: (id: string) => api.delete(`/superadmin/team/${id}`),
};

export const appCatalogApi = {
  list: () => api.get("/superadmin/applications"),
  create: (data: AppCatalogInput) => api.post("/superadmin/applications", data),
  update: (id: string, data: AppCatalogInput) => api.patch(`/superadmin/applications/${id}`, data),
  delete: (id: string) => api.delete(`/superadmin/applications/${id}`),
  uploadIcon: (id: string, file: File) => {
    const form = new FormData();
    form.append("file", file);
    return api.post(`/superadmin/applications/${id}/icon`, form, {
      headers: { "Content-Type": "multipart/form-data" },
    });
  },
};
