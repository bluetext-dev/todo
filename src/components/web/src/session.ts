/// What the page knows about who is here. `unfinished` is a sign-in that did not work out.
export type Session = "signedIn" | "signedOut" | "unfinished" | "unreachable";

// The gateway's token handler. It keeps the tokens; the page only ever has a cookie.
async function ask(path: string, form?: string) {
  const answer = await fetch(`/apps/token-handler/${path}`, {
    method: form === undefined ? "GET" : "POST",
    headers: { "token-handler-version": "1", "content-type": "application/x-www-form-urlencoded" },
    body: form,
    signal: AbortSignal.timeout(10_000),
  });
  return { ok: answer.ok, status: answer.status, body: await answer.text() };
}

/// Who is here when the page opens. Curity sends the browser back with `?code=…`, or with
/// `?error=…`, and that ends a sign-in.
export async function start(): Promise<Session> {
  const query = window.location.search;
  if (!/[?&](code|error)=/.test(query)) return renew();
  window.history.replaceState({}, "", "/");
  const ended = await ask("login/end", query.slice(1)).catch(() => undefined);
  if (ended?.ok) return "signedIn";
  // An address from an old sign-in ends nothing, but says nothing about the session either.
  const session = await renew();
  return session === "signedOut" ? "unfinished" : session;
}

/// Is there still a session? The access token behind the cookie lasts five minutes, and is
/// renewed here when it has run out, or is about to. The refresh token that renews it works
/// only once, so of all the tabs one at a time may do this.
export function renew(): Promise<Session> {
  return navigator.locks.request("session", async () => {
    try {
      const session = JSON.parse((await ask("session")).body);
      if (session.is_logged_in && session.access_token_expires_in > 5) return "signedIn";
      const renewed = await ask("refresh", "");
      if (renewed.ok) return "signedIn";
      return renewed.status === 401 ? "signedOut" : "unreachable";
    } catch {
      return "unreachable";
    }
  });
}

export const signIn = () => leave("login/start");
export const signOut = () => leave("logout");

/// Go to the address that the token handler answers with. This returns only if that failed.
async function leave(path: "login/start" | "logout"): Promise<Session> {
  const answer = await ask(path, "").catch(() => undefined);
  if (!answer?.ok) return "unreachable";
  const { authorization_url, logout_url } = JSON.parse(answer.body);
  window.location.href = authorization_url ?? logout_url ?? "/";
  return new Promise(() => {});
}
