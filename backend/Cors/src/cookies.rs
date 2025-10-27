use actix_session::CookieSession;
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    std::env::set_var("RUST_LOG", "actix_web=info");
    env_logger::init();

    HttpServer::new(|| {
        App::new()
        .wrap(CookieSession::signed(&[0; 32]).secure(false))
        .data(establish_connection())
        .route("products", web::get().to(product_list))
    })
    .bind(("127.0.0.1", 9400))?
    .run()
    .await
}