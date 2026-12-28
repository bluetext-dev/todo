use bluetext::call_context;

/// Who is calling. Every gate takes it.
#[call_context]
#[derive(Clone, Debug)]
pub struct Context {
    /// The person's id at Curity.
    #[caller]
    pub person: String,
}
