pub mod errors;

use std::{borrow::Cow, sync::Arc};

use crate::routes::errors::RouterError;

pub struct Router {
    path_router: PathRouter,
}

#[derive(Clone, Copy)]
pub struct RouteId(usize);

impl RouteId {
    fn next(&self) -> RouteId {
        RouteId(
            self.0
                .checked_add(1)
                .expect("Reached `usize::MAX` routes count"),
        )
    }
}

impl Router {
    pub fn new(path_router: PathRouter) -> Self {
        Self { path_router }
    }
}

pub struct PathRouter {
    routes: Arc<matchit::Router<RouteId>>,
    current_id: RouteId,
}

impl PathRouter {
    pub fn insert(&mut self, path: Cow<'static, str>) -> Result<(), RouterError> {
        let routes = Arc::make_mut(&mut self.routes);

        routes
            .insert(path, self.current_id.next())
            .map_err(Into::into)
    }
}

impl Default for PathRouter {
    fn default() -> Self {
        Self {
            routes: Default::default(),
            current_id: RouteId(0),
        }
    }
}
