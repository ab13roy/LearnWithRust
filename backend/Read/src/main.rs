async fn product_show(id: web::Path<i32>, conn: web::Data<SqliteConnection>)
	-> Result<impl Responder> {
	match product::show_product(*id, &conn) {
		Ok(product) => Ok(web::Json(product)),
		Err(error) => Err(actix_web::error::ErrorNotFound(error))
	}
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
			.data(establish_connection())
            .route("products/{id}", web::get().to(product_show))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}