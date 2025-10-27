use actix_web::{web, Responder, HttpResponse,HttpServer,App};
use diesel::sqlite::SqliteConnection;
use diesel::{RunQueryDsl, QueryDsl, Connection};
use anyhow::Result;

async fn product_update(id: web::Path<i32>, product: web::Json<FormProduct>, conn: web::Data<SqliteConnection>)
	-> actix_web::Result<impl Responder> {
	match update_product(*id, product.clone(), &conn) {
		Ok(_) => Ok(HttpResponse::Ok()),
		Err(error) => Err(actix_web::error::ErrorInternalServerError(error))
	}
}

use ::shoe_store::establish_connection;
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
			.data(establish_connection())
            .route("products/{id}", web::put().to(product_update))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}