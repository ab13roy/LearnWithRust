#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App, body::Body};
	use diesel::Connection;
	use ::shoe_store::establish_connection_test;
	use ::shoe_store::models::NewCompleteProduct;

    #[actix_rt::test]
    async fn test_product_searching() {
		let connection = establish_connection_test();
		connection.begin_test_transaction().unwrap();

		let mut app = test::init_service(
			App::new()
				.data(connection)
				.route("products", web::post().to(product_create))
				.route("products", web::get().to(product_search))
		).await;

		let body =
			NewCompleteProduct {
				product: NewProduct {
					name: "Boots".to_string(),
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

		let req = test::TestRequest::post().set_json(&body).uri("/products").to_request();
		let resp = test::call_service(&mut app, req).await;

		assert!(resp.status().is_success());

		let body =
			NewCompleteProduct {
				product: NewProduct {
					name: "Sandals".to_string(),
					cost: 15.00,
					active: true
				},
				variants: vec![
					NewVariantValue {
						variant: NewVariant {
							name: "size".to_string()
						},
						values: vec![
							Some(20.to_string()),
						]
					}
				]
			};

		let req = test::TestRequest::post().set_json(&body).uri("/products").to_request();
		let resp = test::call_service(&mut app, req).await;

		assert!(resp.status().is_success());

        let req = test::TestRequest::get().uri("/products?search=Sandals").to_request();
        let mut resp = test::call_service(&mut app, req).await;

        let body = resp.take_body();
        let body = body.as_ref().unwrap();

        let result = vec![(Product {
            id: 2,
			name: "Sandals".to_string(),
			cost: 15.00,
            active: true
        }, vec![
            (ProductVariant {
                id: 5,
                variant_id: 1,
                product_id: 2,
                value: Some(20.to_string())
            },
            Variant {
                id: 1,
                name: "size".to_string()
            })
        ])];
        assert_eq!(
            &Body::from(
                serde_json::to_string(&result).unwrap()
            ),
            body
        );
    }
}
