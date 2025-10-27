mod product;

use actix_web::{web, App, HttpServer, Responder, HttpResponse, Result};
use diesel::sqlite::SqliteConnection;
use product::create_product;
use ::shoe_store::models::*;
use ::shoe_store::establish_connection;
use serde::{Deserialize};

#[derive(Deserialize)]
struct QueryParamsList {
	limit: i64
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
    		.data(establish_connection()) // This is a data wrapper, where we passed our database connection
            .route("products", web::get().to(product_list)) // our route to list products
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

async fn product_list(query_param_list: web::Query<QueryParamsList>, conn: web::Data<SqliteConnection>)
	-> Result<impl Responder> {
	match list_products(query_param_list.limit, &conn) {
		Ok(products) => Ok(web::Json(products)),
		Err(error) => Err(actix_web::error::ErrorInternalServerError(error))
	}
}