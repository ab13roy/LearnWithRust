use actix_web::middleware::Logger;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    std::env::set_var("RUST_LOG", "actix_web=info");
    env_logger::init();

    HttpServer::new(|| {
        App::new()
            .wrap(Logger::default()) // This is to register a middleware
            .wrap(Logger::new("%a %{User-Agent}i"))
			.data(establish_connection())
            .route("products", web::get().to(product_list))
    })
    .bind(("127.0.0.1", 9400))?
    .run()
    .await
}