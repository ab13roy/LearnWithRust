async fn product_delete(id: web::Path<i32>, conn: web::Data<SqliteConnection>)
	-> actix_web::Result<impl Responder> {
		match delete_product(*id, &conn) {
			Ok(_) => Ok(HttpResponse::Ok()),
			Err(error) => Err(actix_web::error::ErrorInternalServerError(error))
		}
	}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
			.data(establish_connection())
            .route("products/{id}", web::delete().to(product_delete))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}