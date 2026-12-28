import { startTransition, useActionState, useEffect, useOptimistic, useState, type MouseEvent } from "react";
import { Driver, type CallOutcome, type wire } from "./links/api";
import { renew } from "./session";

type Answer = CallOutcome<wire.TodoListWire, wire.RefusalWire, wire.AuthRefusalWire>;
type Call = { make: () => Promise<Answer>; undo?: () => void };
type Change = (todos: wire.TodoWire[]) => wire.TodoWire[];
type Shown = { todos?: wire.TodoWire[]; problem?: string };

const api = new Driver();

const refusals: Record<wire.RefusalWire["kind"], string> = {
  noSuchTodo: "That todo is gone.",
  titleEmpty: "A todo needs a title.",
};

// The list moves when a todo is ticked or removed. The second click of a double click would
// then land on another todo.
function onlyOnce(event: MouseEvent) {
  if (event.detail > 1) {
    event.preventDefault();
    event.stopPropagation();
  }
}

export function Todos({ onSignedOut }: { onSignedOut: () => void }) {
  const [title, setTitle] = useState("");

  // Every call answers with the whole list, so every call ends the same way. React makes them
  // one after another, so the list on the page is always the newest.
  const [{ todos, problem }, send, busy] = useActionState(async (shown: Shown, { make, undo }: Call): Promise<Shown> => {
    let answer = await make();
    let session;
    if (answer.kind === "failed" && answer.error.kind === "authRefused") {
      session = await renew();
      if (session === "signedIn") answer = await make();
    }
    if (answer.kind === "ok") return { todos: answer.value.todos };

    undo?.();
    if (answer.error.kind === "refused") {
      // The list here may be old: the todo may have been removed in another tab.
      const newest = await api.listTodos();
      const problem = refusals[answer.error.refusal.kind];
      return { todos: newest.kind === "ok" ? newest.value.todos : shown.todos, problem };
    }
    if (answer.error.kind === "authRefused" && session !== "unreachable") onSignedOut();
    else console.error("no answer from the api", answer.error);
    return { ...shown, problem: "The app cannot be reached right now. Try again in a moment." };
  }, {});
  // What a call will do to the list shows at once, and goes away again if the call fails.
  const [list, expect] = useOptimistic(todos, (todos, change: Change) => todos && change(todos));
  const run = (call: Call, change: Change = (todos) => todos) =>
    startTransition(() => {
      expect(change);
      send(call);
    });

  const load = () => run({ make: () => api.listTodos() });
  useEffect(load, []);

  const add = () => {
    setTitle("");
    run({ make: () => api.addTodo({ title }), undo: () => setTitle((typed) => typed || title) });
  };
  const setDone = (id: string, done: boolean) =>
    run({ make: () => api.setDone(id, { done }) }, (todos) =>
      todos.map((todo) => (todo.id === id ? { ...todo, done } : todo)),
    );
  const remove = (id: string) =>
    run({ make: () => api.removeTodo(id) }, (todos) => todos.filter((todo) => todo.id !== id));

  return (
    <>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (title.trim()) add();
        }}
      >
        <input
          aria-label="What needs doing?"
          placeholder="What needs doing?"
          autoComplete="off"
          autoFocus
          value={title}
          onChange={(event) => setTitle(event.target.value)}
        />
        <button>Add</button>
      </form>
      <p role="alert">{problem}</p>
      {!list && problem && <button onClick={load}>Try again</button>}
      {list?.length === 0 && <p>Nothing to do yet.</p>}
      <ul tabIndex={-1} onClickCapture={onlyOnce}>
        {list?.map((todo) => (
          <li key={todo.id}>
            <label>
              <input type="checkbox" checked={todo.done} onChange={() => setDone(todo.id, !todo.done)} />
              <span>{todo.title}</span>
            </label>
            <button
              className="quiet"
              aria-label={`Remove ${todo.title}`}
              onClick={(event) => {
                // The button goes away. With a keyboard, the next Tab goes on from the list.
                event.currentTarget.closest("ul")?.focus();
                remove(todo.id);
              }}
            >
              Remove
            </button>
          </li>
        ))}
      </ul>
      {busy && <p className="wait">One moment…</p>}
    </>
  );
}
