use actix_session::Session;

async fn product_list(session: Session, query_param_list: web::Query<QueryParamsList>, conn: web::Data<SqliteConnection>)
	-> actix_web::Result<impl Responder> {
    if let Ok(Some(_)) = session.get::<bool>("login") {
        match list_products(query_param_list.limit, &conn) {
            Ok(products) => Ok(web::Json(products)),
            Err(error) => Err(actix_web::error::ErrorInternalServerError(error))
        }
    } else {
        Err(actix_web::error::ErrorUnauthorized("unauthorized"))
    }
}