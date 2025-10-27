#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App};
    use diesel::Connection;
    use ::shoe_store::establish_connection_test;
    use ::shoe_store::models::{NewCompleteProduct, NewProduct, NewVariantValue, NewVariant};

    #[actix_rt::test]
    async fn test_product_creation_is_ok() {
        let connection = establish_connection_test();
        connection.begin_test_transaction().unwrap();

        // We can mock the server with init_service.
        let mut app = test::init_service(
            App::new()
              .data(connection)
              .route("products", web::post().to(product_create))
        ).await;

        let body =
          NewCompleteProduct {
            product: NewProduct {
              name: "boots".to_string(),
              cost: 13.23,
              active: true
            },
            variants: vec![
              NewVariantValue {
                variant: NewVariant {
                  name: "size".to_string()
                },
                values: vec![
                  Some(12.to_string()),
                  Some(14.to_string()),
                  Some(16.to_string()),
                  Some(18.to_string())
                ]
              }
            ]
          };

        // We test our endpoint by sending the body through a post request.
        let req = test::TestRequest::post().set_json(&body).uri("/products").to_request();
        let resp = test::call_service(&mut app, req).await;

        // Expect a 200 response.
        assert!(resp.status().is_success());
    }
}