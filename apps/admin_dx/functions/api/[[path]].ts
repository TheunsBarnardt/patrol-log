/** Cloudflare Pages Function — proxy /api/* to Workers (same pattern as React admin). */
export async function onRequest(context: {
  request: Request;
  params: { path?: string | string[] };
  env: { API_BASE?: string };
}): Promise<Response> {
  const upstream =
    context.env.API_BASE ?? "https://patrol-log-api.theuns-barnardt.workers.dev";
  const pathParts = context.params.path;
  const suffix = Array.isArray(pathParts)
    ? pathParts.join("/")
    : pathParts ?? "";
  const url = new URL(context.request.url);
  const target = `${upstream.replace(/\/$/, "")}/${suffix}${url.search}`;
  const headers = new Headers(context.request.headers);
  headers.delete("host");
  return fetch(target, {
    method: context.request.method,
    headers,
    body: ["GET", "HEAD"].includes(context.request.method)
      ? undefined
      : context.request.body,
    redirect: "manual",
  });
}
