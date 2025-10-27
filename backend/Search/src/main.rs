#[derive(Deserialize, Clone)]
struct QueryParamsSearch {
	search: String
}

async fn product_search(search_param: web::Query<QueryParamsSearch>, conn: web::Data<SqliteConnection>)
	-> actix_web::Result<impl Responder> {
		match search_products(search_param.search.clone(), &conn) {
			Ok(products) => Ok(web::Json(products)),
			Err(error) => Err(actix_web::error::ErrorInternalServerError(error))
		}
	}


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
			.data(establish_connection())
            .route("products", web::get().to(product_search))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
