use http::Method as HttpMethod;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Method(HttpMethod);

impl Method {
    pub const GET: Self = Self(HttpMethod::GET);
    pub const POST: Self = Self(HttpMethod::POST);
    pub const PUT: Self = Self(HttpMethod::PUT);
    pub const DELETE: Self = Self(HttpMethod::DELETE);
    pub const PATCH: Self = Self(HttpMethod::PATCH);
    pub const HEAD: Self = Self(HttpMethod::HEAD);
    pub const OPTIONS: Self = Self(HttpMethod::OPTIONS);
    pub const CONNECT: Self = Self(HttpMethod::CONNECT);
    pub const TRACE: Self = Self(HttpMethod::TRACE);

    pub fn as_http(&self) -> &HttpMethod {
        &self.0
    }

    pub fn into_http(self) -> HttpMethod {
        self.0
    }
}

impl From<HttpMethod> for Method {
    fn from(method: HttpMethod) -> Self {
        Self(method)
    }
}

impl From<Method> for HttpMethod {
    fn from(method: Method) -> Self {
        method.0
    }
}
