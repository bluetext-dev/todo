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
    /// A person's todos: what is left to do first, and what is done after it.
    pub async fn list(&self, person: &str) -> Vec<Todo> {
        let mut todos = self.parts().state().todos_of(person).await;
        todos.sort_by_key(|todo| todo.done);
        todos
    }

    pub async fn add(&self, person: &str, title: &str) -> Result<Vec<Todo>, TitleEmpty> {
        let title = title.trim();
        if title.is_empty() {
            return Err(TitleEmpty);
        }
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
