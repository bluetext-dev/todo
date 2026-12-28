import { useState, useTransition } from "react";
import { renew, signIn, signOut, type Session } from "./session";
import { Todos } from "./todos";

const notes: Record<Exclude<Session, "signedIn">, string> = {
  signedOut: "Sign in to see your list. If you are new here, you can create an account on the next page.",
  unfinished: "That sign-in did not finish. Please try again.",
  unreachable: "The app cannot be reached right now. Try again in a moment.",
};

export function App({ start }: { start: Session }) {
  const [session, setSession] = useState(start);
  const [busy, startWork] = useTransition();
  const press = (work: () => Promise<Session>) => () => startWork(async () => setSession(await work()));

  return (
    <main>
      <header>
        <h1>Todos</h1>
        {session === "signedIn" && <button className="quiet" disabled={busy} onClick={press(signOut)}>Sign out</button>}
      </header>
      {session === "signedIn" ? (
        <Todos onSignedOut={() => setSession("signedOut")} />
      ) : (
        <>
          <p role="status">{notes[session]}</p>
          {session === "unreachable" ? (
            <button disabled={busy} onClick={press(renew)}>Try again</button>
          ) : (
            <button disabled={busy} onClick={press(signIn)}>Sign in</button>
          )}
        </>
      )}
    </main>
  );
}
