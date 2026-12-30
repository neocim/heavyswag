use std::{future::Future, pin::Pin};

use crate::{request::Request, response::Response};

pub trait Handler: Send + Sync + 'static {
    fn call(&self, request: Request) -> Pin<Box<dyn Future<Output = Response> + Send + '_>>;
}
