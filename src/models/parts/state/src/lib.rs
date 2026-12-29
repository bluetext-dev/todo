use bluetext::{StateType, link_driver_client, link_driver_client_set, model_part, model_part_set};
use links::store::{Identifier, Term};
use serde::{Deserialize, Serialize};

/// One todo, as it is stored.
#[derive(Clone, Serialize, Deserialize, StateType)]
pub struct Todo {
    pub id: String,
    pub person: String,
    pub title: String,
    pub done: bool,
}

impl Todo {
    pub fn new(person: &str, title: &str) -> Self {
        Todo {
            // Later ids sort after earlier ones, so sorting by id is sorting by age.
            id: uuid::Uuid::now_v7().to_string(),
            person: person.to_string(),
            title: title.to_string(),
            done: false,
        }
    }
}

/// A todo that was read, and the version it had then.
pub struct Found {
    pub todo: Todo,
    version: u64,
}

#[link_driver_client]
struct Store {
    driver: links::store::bluetext::Driver,
    #[state_variable(generate(lookup_with_cas, list_where, insert, put_if_unchanged, remove))]
    todos: links::store::Collection<Todo>,
}

#[link_driver_client_set(part = "state")]
struct StateLinkClients {
    store: Store,
}

#[model_part_set(part = "state")]
struct StateParts {}

#[model_part(link_clients = link_clients, parts = parts)]
pub struct State {
    link_clients: StateLinkClients,
    parts: StateParts,
}

impl State {
    /// A person's todos, oldest first, a thousand at most. An app where people have more would read
    /// them a page at a time.
    pub async fn todos_of(&self, person: &str) -> Vec<Todo> {
        let theirs = [Term::Equals(field("person").into(), person.into())];
        let store = self.link_clients().store();
        let rows = store
            .list_where_todos(None, &theirs, &field("id"), 1000)
            .await;
        let rows = rows.unwrap_or_else(|e| panic!("listing the todos: {e}"));
        rows.into_iter().map(|(_, todo)| todo).collect()
    }

    pub async fn find(&self, id: &str) -> Option<Found> {
        let store = self.link_clients().store();
        let read = store.lookup_with_cas_todos(None, id).await;
        let (todo, version) = read.unwrap_or_else(|e| panic!("reading a todo: {e}"))?;
        Some(Found { todo, version })
    }

    pub async fn insert(&self, todo: &Todo) {
        let store = self.link_clients().store();
        let written = store.insert_todos(None, &todo.id, todo).await;
        written.unwrap_or_else(|e| panic!("saving a new todo: {e}"));
    }

    /// Save a change. If the todo was changed or removed since it was read, that stands.
    pub async fn save(&self, Found { todo, version }: &Found) {
        let store = self.link_clients().store();
        let written = store
            .put_if_unchanged_todos(None, &todo.id, todo, *version)
            .await;
        written.unwrap_or_else(|e| panic!("saving a todo: {e}"));
    }

    pub async fn remove(&self, id: &str) {
        let store = self.link_clients().store();
        let removed = store.remove_todos(None, id).await;
        removed.unwrap_or_else(|e| panic!("removing a todo: {e}"));
    }
}

fn field(name: &str) -> Identifier {
    Identifier::parse(name).expect("a valid field name")
}
