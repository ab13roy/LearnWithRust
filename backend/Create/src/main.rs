mod product;

use actix_web::{web, App, HttpServer, Responder, HttpResponse, Result};
use diesel::sqlite::SqliteConnection;
use product::create_product;
use ::shoe_store::models::*;
use ::shoe_store::establish_connection;

async fn product_create(product: web::Json<NewCompleteProduct>) -> Result<impl Responder> {
	let connection = establish_connection();
	match create_product(product.clone(), &connection) {
		Ok(_) => Ok(HttpResponse::Ok()),
		Err(error) => Err(actix_web::error::ErrorInternalServerError(error))
	}
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("products", web::post().to(product_create))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

async fn product_list(conn: web::Data<SqliteConnection>)
    -> Result<impl Responder> {
    match list_products(&conn) {
        Ok(products) => Ok(web::Json(products)),
        Err(error) => Err(actix_web::error::ErrorInternalServerError(error))
    }
}