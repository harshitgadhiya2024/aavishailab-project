import axios, { AxiosInstance, AxiosError } from "axios";
import { getSession, signOut } from "next-auth/react";
import { isDemo, resolveDemo } from "@/lib/demo";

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

export function createApiClient(): AxiosInstance {
  const client = axios.create({
    baseURL: API_URL,
    headers: { "Content-Type": "application/json" },
    timeout: 30000,
  });

  client.interceptors.request.use(async (config) => {
    if (isDemo) {
      const data = resolveDemo(config);
      config.adapter = async () => ({
        data,
        status: 200,
        statusText: "OK",
        headers: { "content-type": "application/json" },
        config,
      });
      return config;
    }
    if (!config.headers.Authorization) {
      const session = await cachedSession();
      const token = (session as any)?.accessToken;
      if (token) config.headers.Authorization = `Bearer ${token}`;
    }
    return config;
  });

  client.interceptors.response.use(
    (res) => res,
    async (error: AxiosError) => {
      const original = error.config as (typeof error.config & { _retry?: boolean });
      if (error.response?.status === 401) {
        // The token may just be older than the session cache: look the
        // session up fresh (refreshing the token) and retry once before
        // deciding the employee is signed out.
        if (original && !original._retry) {
          original._retry = true;
          const session = await cachedSession(true);
          const token = (session as any)?.accessToken;
          if (token && !(session as any)?.error) {
            original.headers.Authorization = `Bearer ${token}`;
            return client(original);
          }
        }
        await signOut({ callbackUrl: "/login" });
      }
      return Promise.reject(error);
    }
  );

  return client;
}

export const api = createApiClient();

export const portalApi = {
  signup: (data: { company_code: string; email: string; password: string }) =>
    api.post("/api/v1/portal/signup", data),
  forgotPassword: (data: { company_code: string; email: string }) =>
    api.post("/api/v1/portal/forgot-password", data),
  resetPassword: (data: { token: string; new_password: string }) =>
    api.post("/api/v1/portal/reset-password", data),
  me: () => api.get("/api/v1/portal/me"),
  changePassword: (data: { current_password: string; new_password: string }) =>
    api.post("/api/v1/portal/change-password", data),
  devices: () => api.get("/api/v1/portal/devices"),
  deleteDevice: (id: string) => api.delete(`/api/v1/portal/devices/${id}`),
  activity: (params?: Record<string, unknown>) =>
    api.get("/api/v1/portal/activity", { params }),
  activityStats: (params?: Record<string, unknown>) =>
    api.get("/api/v1/portal/activity/stats", { params }),
  /** Ask the company for an exception to what an activity row stopped. */
  requestAccess: (data: { event_id: string; reason: string }) =>
    api.post("/api/v1/portal/access-requests", data),
  accessRequests: () => api.get("/api/v1/portal/access-requests"),
  /** Everything the dashboard shows for one period ({start, end, tz}). */
  overview: (params: { start: string; end: string; tz: string }) =>
    api.get("/api/v1/portal/overview", { params }),
  // Own screenshots only (the employee comes from the token). Read + reason;
  // there is deliberately no delete call here.
  screenshots: (params: { date: string; tz: string; day_reset?: number }) =>
    api.get("/api/v1/portal/screenshots", { params }),
  setScreenshotReason: (id: string, reason: string) =>
    api.put(`/api/v1/portal/screenshots/${id}/reason`, { reason }),
  notifications: () => api.get("/api/v1/portal/notifications"),
  markNotificationsRead: () => api.post("/api/v1/portal/notifications/read"),
  markNotificationRead: (id: string) => api.post(`/api/v1/portal/notifications/${id}/read`),
  withdrawAccessRequest: (id: string) => api.post(`/api/v1/portal/access-requests/${id}/withdraw`),
  /** The published native installer (.pkg / .msi / .deb) for every platform. */
  installers: () => api.get("/api/v1/portal/installers"),
  enrollDevice: () => api.post("/api/v1/portal/enroll-device"),
};
