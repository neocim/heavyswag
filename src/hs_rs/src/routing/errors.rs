#[derive(Debug, thiserror::Error)]
pub enum RouterError {
    #[error("Invalid route: {0}")]
    InsertRouteError(#[from] matchit::InsertError),
}
