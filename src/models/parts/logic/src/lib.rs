use std::sync::Arc;

use bluetext::{link_driver_client_set, model_part, model_part_set};
use todo_part_state::{Found, State, Todo};

#[link_driver_client_set(part = "logic")]
struct LogicLinkClients {}

#[model_part_set(part = "logic")]
struct LogicParts {
    state: Arc<State>,
}

#[model_part(link_clients = link_clients, parts = parts)]
pub struct Logic {
    link_clients: LogicLinkClients,
    parts: LogicParts,
}

/// Why a new todo is refused.
pub struct TitleEmpty;

impl Logic {
    /// A person's todos.
    pub async fn list(&self, person: &str) -> Vec<Todo> {
        in_order(self.parts().state().todos_of(person).await)
    }

    pub async fn add(&self, person: &str, title: &str) -> Result<Vec<Todo>, TitleEmpty> {
        let title = checked(title)?;
        self.parts().state().insert(&Todo::new(person, title)).await;
        Ok(self.list(person).await)
    }

    pub async fn set_done(&self, mut found: Found, done: bool) -> Vec<Todo> {
        found.todo.done = done;
        self.parts().state().save(&found).await;
        self.list(&found.todo.person).await
    }

    pub async fn remove(&self, found: Found) -> Vec<Todo> {
        self.parts().state().remove(&found.todo.id).await;
        self.list(&found.todo.person).await
    }
}

/// The title without the space around it, if anything is left.
fn checked(title: &str) -> Result<&str, TitleEmpty> {
    let title = title.trim();
    if title.is_empty() {
        return Err(TitleEmpty);
    }
    Ok(title)
}

/// What is left to do first, and what is done after it.
fn in_order(mut todos: Vec<Todo>) -> Vec<Todo> {
    todos.sort_by_key(|todo| todo.done);
    todos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_todo_needs_a_title() {
        assert!(matches!(checked("   "), Err(TitleEmpty)));
    }

    #[test]
    fn the_space_around_a_title_is_dropped() {
        assert!(matches!(checked(" Buy milk "), Ok("Buy milk")));
    }

    #[test]
    fn what_is_done_comes_last() {
        let mut todos = ["Buy milk", "Call Ada", "Read"].map(|title| Todo::new("me", title));
        todos[0].done = true;
        let titles = in_order(todos.into()).into_iter().map(|todo| todo.title);
        assert_eq!(titles.collect::<Vec<_>>(), ["Call Ada", "Read", "Buy milk"]);
    }
}
