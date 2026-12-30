use crate::body::Body;

pub type Request<T = Body> = http::Request<T>;
