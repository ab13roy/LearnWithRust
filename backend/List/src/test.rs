
#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App, body::Body};

	use diesel::Connection;
	use ::shoe_store::establish_connection_test;
	use ::shoe_store::models::{NewCompleteProduct, NewProduct, NewVariantValue, NewVariant};

    #[actix_rt::test]
    async fn test_product_list() {
		let connection = establish_connection_test();
		connection.begin_test_transaction().unwrap();

		let mut app = test::init_service(
			App::new()
				.data(connection)
				.route("products", web::post().to(product_create))
				.route("products", web::get().to(product_list))
		).await;

        let shoes = vec![("Boots", 14.00), ("High Heels", 19.23), ("Running Shoes", 21.90),
                         ("Tennis Shoes", 15.67), ("Hiking Boots", 18.72), ("Flip Flops", 10.5)];

        for shoe in shoes {
            let body =
                NewCompleteProduct {
                    product: NewProduct {
                        name: shoe.0.to_string(),
                        cost: shoe.1,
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
        }

        let req = test::TestRequest::get().uri("/products?limit=5").to_request();
        let mut resp = test::call_service(&mut app, req).await;

        let body = resp.take_body();
        let body = body.as_ref().unwrap();
        // We just need to assert that we actually are receiving the products as expected
        assert_eq!(
            &Body::from(
                "[[{\"id\":1,\"name\":\"Boots\",\"cost\":14.0,\"active\":true},[[{\"id\":1,\"variant_id\":1,\"product_id\":1,\"value\":\"12\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":2,\"variant_id\":1,\"product_id\":1,\"value\":\"14\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":3,\"variant_id\":1,\"product_id\":1,\"value\":\"16\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":4,\"variant_id\":1,\"product_id\":1,\"value\":\"18\"},{\"id\":1,\"name\":\"size\"}]]],[{\"id\":2,\"name\":\"High Heels\",\"cost\":19.23,\"active\":true},[[{\"id\":5,\"variant_id\":1,\"product_id\":2,\"value\":\"12\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":6,\"variant_id\":1,\"product_id\":2,\"value\":\"14\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":7,\"variant_id\":1,\"product_id\":2,\"value\":\"16\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":8,\"variant_id\":1,\"product_id\":2,\"value\":\"18\"},{\"id\":1,\"name\":\"size\"}]]],[{\"id\":3,\"name\":\"Running Shoes\",\"cost\":21.9,\"active\":true},[[{\"id\":9,\"variant_id\":1,\"product_id\":3,\"value\":\"12\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":10,\"variant_id\":1,\"product_id\":3,\"value\":\"14\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":11,\"variant_id\":1,\"product_id\":3,\"value\":\"16\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":12,\"variant_id\":1,\"product_id\":3,\"value\":\"18\"},{\"id\":1,\"name\":\"size\"}]]],[{\"id\":4,\"name\":\"Tennis Shoes\",\"cost\":15.67,\"active\":true},[[{\"id\":13,\"variant_id\":1,\"product_id\":4,\"value\":\"12\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":14,\"variant_id\":1,\"product_id\":4,\"value\":\"14\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":15,\"variant_id\":1,\"product_id\":4,\"value\":\"16\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":16,\"variant_id\":1,\"product_id\":4,\"value\":\"18\"},{\"id\":1,\"name\":\"size\"}]]],[{\"id\":5,\"name\":\"Hiking Boots\",\"cost\":18.72,\"active\":true},[[{\"id\":17,\"variant_id\":1,\"product_id\":5,\"value\":\"12\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":18,\"variant_id\":1,\"product_id\":5,\"value\":\"14\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":19,\"variant_id\":1,\"product_id\":5,\"value\":\"16\"},{\"id\":1,\"name\":\"size\"}],[{\"id\":20,\"variant_id\":1,\"product_id\":5,\"value\":\"18\"},{\"id\":1,\"name\":\"size\"}]]]]"
            ),
            body
        );
    }
}