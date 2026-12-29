use std::sync::Arc;

use bluetext::{link_driver_client_set, model_part, model_part_impl, model_part_set};
use todo_call_context::Context;
use todo_part_logic::{Logic, TitleEmpty};
use todo_part_state::{Found, State, Todo};

#[link_driver_client_set(part = "gates")]
struct GatesLinkClients {}

#[model_part_set(part = "gates")]
struct GatesParts {
    logic: Arc<Logic>,
    state: Arc<State>,
}

#[model_part(link_clients = link_clients, parts = parts)]
pub struct Gates {
    link_clients: GatesLinkClients,
    parts: GatesParts,
}

/// Why a call is refused.
pub enum Refused {
    NoSuchTodo,
    TitleEmpty,
}

#[model_part_impl]
impl Gates {
    pub async fn list(&self, ctx: &Context) -> Vec<Todo> {
        self.parts().logic().list(&ctx.person).await
    }

    pub async fn add(&self, ctx: &Context, title: &str) -> Result<Vec<Todo>, Refused> {
        let added = self.parts().logic().add(&ctx.person, title).await;
        added.map_err(|TitleEmpty| Refused::TitleEmpty)
    }

    pub async fn set_done(
        &self,
        ctx: &Context,
        id: &str,
        done: bool,
    ) -> Result<Vec<Todo>, Refused> {
        let found = self.their_own(ctx, id).await?;
        Ok(self.parts().logic().set_done(found, done).await)
    }

    pub async fn remove(&self, ctx: &Context, id: &str) -> Result<Vec<Todo>, Refused> {
        let found = self.their_own(ctx, id).await?;
        Ok(self.parts().logic().remove(found).await)
    }

    /// The caller's own todo. Somebody else's is refused as if it did not exist.
    async fn their_own(&self, ctx: &Context, id: &str) -> Result<Found, Refused> {
        let found = self.parts().state().find(id).await;
        found
            .filter(|found| is_theirs(ctx, &found.todo))
            .ok_or(Refused::NoSuchTodo)
    }
}

/// A todo belongs to the person who added it, and to nobody else.
fn is_theirs(ctx: &Context, todo: &Todo) -> bool {
    todo.person == ctx.person
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_reaches_the_todo_of_somebody_else() {
        let caller = |person: &str| Context {
            person: person.to_string(),
        };
        let todo = Todo::new("ada", "Buy milk");
        assert!(is_theirs(&caller("ada"), &todo));
        assert!(!is_theirs(&caller("eve"), &todo));
    }
}
