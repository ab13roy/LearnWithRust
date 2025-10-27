#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App, body::Body};
	use diesel::Connection;
	use ::shoe_store::establish_connection_test;
	use ::shoe_store::models::{NewCompleteProduct, NewProduct, NewVariantValue, NewVariant};

    #[actix_rt::test]
    async fn test_product_creation_is_ok() {
		let connection = establish_connection_test();
		connection.begin_test_transaction().unwrap();

		let mut app = test::init_service(
			App::new()
				.data(connection)
				.route("products", web::post().to(product_create))
				.route("products/{id}", web::put().to(product_update))
                .route("products/{id}", web::get().to(product_show))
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

		let req = test::TestRequest::post().set_json(&body).uri("/products").to_request();
		let resp = test::call_service(&mut app, req).await;

		assert!(resp.status().is_success());

        let body =
            FormProduct {
                product: NewProduct {
                    name: "high heels".to_string(),
                    cost: 15.00,
                    active: true
                },
                variants: vec![
                    FormProductVariantComplete {
                        variant: Some(FormVariant {
                            id: Some(1),
                            name: "size".to_string()
                        }),
                        product_variant: FormProductVariant {
                            id: Some(1),
                            variant_id: Some(1),
                            product_id: 1,
                            value: Some(20.to_string())
                        }
                    }
                ]
            };
        let req = test::TestRequest::put().set_json(&body).uri("/products/1").to_request();
		let resp = test::call_service(&mut app, req).await;

		assert!(resp.status().is_success());

        let req = test::TestRequest::get().uri("/products/1").to_request();
        let mut resp = test::call_service(&mut app, req).await;

        let body = resp.take_body();
        let body = body.as_ref().unwrap();

        let result = (Product {
            id: 1,
            name: "high heels".to_string(),
            cost: 15.00,
            active: true
        }, vec![
            (ProductVariant {
                id: 1,
                variant_id: 1,
                product_id: 1,
                value: Some(20.to_string())
            },
            Variant {
                id: 1,
                name: "size".to_string()
            }),
            (ProductVariant {
                id: 2,
                variant_id: 1,
                product_id: 1,
                value: Some(14.to_string())
            },
            Variant {
                id: 1,
                name: "size".to_string()
            }),
            (ProductVariant {
                id: 3,
                variant_id: 1,
                product_id: 1,
                value: Some(16.to_string())
            },
            Variant {
                id: 1,
                name: "size".to_string()
            }),
            (ProductVariant {
                id: 4,
                variant_id: 1,
                product_id: 1,
                value: Some(18.to_string())
            },
            Variant {
                id: 1,
                name: "size".to_string()
            })
        ]);
        assert_eq!(
            &Body::from(
                serde_json::to_string(&result).unwrap()
            ),
            body
        );
    }
}
