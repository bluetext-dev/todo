use std::time::Duration;

use bluetext::{AuthInput, Deadline};
use links::issuer::bluetext::Driver as Curity;
use todo_call_context::Context;
use todo_part_gates::{Gates, Refused};
use todo_part_state::Todo;

/// What every endpoint is given.
pub struct Api {
    pub gates: Gates,
    pub issuer: Curity,
    pub audience: String,
}

#[bluetext_macros::endpoint_set(interface = "app")]
pub mod app {
    use super::*;

    pub async fn authenticate_person(
        api: &Api,
        input: &AuthInput,
    ) -> Result<Context, wire::AuthRefusalWire> {
        person(api, input).await
    }

    #[bluetext_macros::endpoint]
    pub async fn list_todos(
        api: &Api,
        ctx: Context,
        _: Option<Deadline>,
    ) -> Result<wire::TodoListWire, wire::RefusalWire> {
        answer(Ok(api.gates.list(&ctx).await))
    }

    #[bluetext_macros::endpoint]
    pub async fn add_todo(
        api: &Api,
        ctx: Context,
        _: Option<Deadline>,
        body: wire::NewTodoWire,
    ) -> Result<wire::TodoListWire, wire::RefusalWire> {
        answer(api.gates.add(&ctx, &body.title).await)
    }

    #[bluetext_macros::endpoint]
    pub async fn set_done(
        api: &Api,
        ctx: Context,
        _: Option<Deadline>,
        id: wire::TodoId,
        body: wire::SetDoneWire,
    ) -> Result<wire::TodoListWire, wire::RefusalWire> {
        answer(api.gates.set_done(&ctx, &id.0, body.done).await)
    }

    #[bluetext_macros::endpoint]
    pub async fn remove_todo(
        api: &Api,
        ctx: Context,
        _: Option<Deadline>,
        id: wire::TodoId,
    ) -> Result<wire::TodoListWire, wire::RefusalWire> {
        answer(api.gates.remove(&ctx, &id.0).await)
    }
}

#[bluetext_macros::endpoint_set(interface = "cli")]
pub mod cli {
    use super::*;

    pub async fn authenticate_person(
        api: &Api,
        input: &AuthInput,
    ) -> Result<Context, wire::AuthRefusalWire> {
        person(api, input).await
    }

    #[bluetext_macros::endpoint]
    pub async fn list_todos(
        api: &Api,
        ctx: Context,
        _: Option<Deadline>,
    ) -> Result<wire::TodoListWire, wire::RefusalWire> {
        answer(Ok(api.gates.list(&ctx).await))
    }

    #[bluetext_macros::endpoint]
    pub async fn add_todo(
        api: &Api,
        ctx: Context,
        _: Option<Deadline>,
        body: wire::NewTodoWire,
    ) -> Result<wire::TodoListWire, wire::RefusalWire> {
        answer(api.gates.add(&ctx, &body.title).await)
    }
}

/// Who is calling, read from the token.
async fn person(api: &Api, input: &AuthInput) -> Result<Context, wire::AuthRefusalWire> {
    let token = input.bearer().ok_or(wire::AuthRefusalWire::NotSignedIn)?;
    let deadline = Deadline::in_(Duration::from_secs(3));
    match api.issuer.verify(token, &api.audience, &deadline).await {
        Ok(verified) => Ok(Context {
            person: verified.subject,
        }),
        Err(e) if e.is_ours() => panic!("asking Curity for its keys: {e}"),
        Err(_) => Err(wire::AuthRefusalWire::NotSignedIn),
    }
}

/// The model's answer, in the shapes that travel.
fn answer(result: Result<Vec<Todo>, Refused>) -> Result<wire::TodoListWire, wire::RefusalWire> {
    let todos = result.map_err(|refused| match refused {
        Refused::NoSuchTodo => wire::RefusalWire::NoSuchTodo,
        Refused::TitleEmpty => wire::RefusalWire::TitleEmpty,
    })?;
    let todos = todos.into_iter().map(|todo| wire::TodoWire {
        id: wire::TodoId(todo.id),
        title: todo.title,
        done: todo.done,
    });
    Ok(wire::TodoListWire {
        todos: todos.collect(),
    })
}
