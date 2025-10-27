#[derive(Clone, Debug, Switch)]
pub enum AppRoute {
    #[to = "/products/{id}"]
    Product(i32),
    #[to = "/"]
    ListProduct,
    #[to = "/page-not-found"]
    PageNotFound(Permissive<String>),
}
pub type AppRouter = Router<AppRoute>;
pub type AppAnchor = RouterAnchor<AppRoute>;