pub mod errors;
pub mod method;

use std::{borrow::Cow, sync::Arc};

use crate::{
    handler::Handler,
    routing::{errors::RouterError, method::Method},
};

pub struct Router {
    path_router: PathRouter,
}

impl Router {
    pub fn new() -> Self {
        Self {
            path_router: Default::default(),
        }
    }

    pub fn route(&mut self, method: Method, path: Cow<'static, str>, handler: impl Handler) {}
}

pub struct PathRouter {
    routes: Arc<matchit::Router<RouteId>>,
    current_id: RouteId,
}

impl PathRouter {
    pub fn insert(&mut self, path: Cow<'static, str>) -> Result<(), RouterError> {
        let routes = Arc::make_mut(&mut self.routes);

        routes.insert(path, self.current_id)?;

        self.current_id.next();
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct RouteId(usize);

impl RouteId {
    fn next(&mut self) {
        self.0 = self
            .0
            .checked_add(1)
            .expect("Reached `usize::MAX` routes count");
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
