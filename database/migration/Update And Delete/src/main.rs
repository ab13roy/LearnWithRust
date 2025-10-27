use diesel::result::Error;
use diesel::Connection;
use ::shoe_store::establish_connection_test;
use ::shoe_store::models::{NewCompleteProduct, NewProduct, NewVariantValue, NewVariant, ProductVariant};

#[test]
fn update_product_test() {
    use ::shoe_store::schema::products_variants::dsl::*;

    let connection = establish_connection_test();
    connection.test_transaction::<_, Error, _>(|| {
        let created_product_id =
            create_product(NewCompleteProduct {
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
            }, &connection).unwrap();

        let vec_product_variant =
            products_variants
                .filter(product_id.eq(created_product_id))
                .load::<ProductVariant>(&connection)
                .unwrap();

        let product_variant =
            vec_product_variant
                .first()
                .unwrap();

        update_product(
            created_product_id,
            FormProduct {
                product: NewProduct {
                    name: "high heels".to_string(),
                    cost: 14.25,
                    active: false
                },
                variants: vec![
                    FormProductVariantComplete {
                        variant: Some(FormVariant {
                            id: None,
                            name: "color".to_string()
                        }),
                        product_variant: FormProductVariant {
                            id: None,
                            product_id: created_product_id,
                            variant_id: None,
                            value: Some("Blue".to_string())
                        }
                    },
                    FormProductVariantComplete {
                        variant: None,
                        product_variant: FormProductVariant {
                            id: Some(product_variant.id),
                            product_id: created_product_id,
                            variant_id: Some(product_variant.variant_id),
                            value: Some(50.to_string())
                        }

                    }
                ]
            },
            &connection
        ).unwrap();

        assert_eq!(
            serde_json::to_string(&show_product(created_product_id, &connection).unwrap()).unwrap(),
            serde_json::to_string(
                &(
                    Product {
                        id: 1,
                        name: "high heels".to_string(),
                        cost: 14.25,
                        active: false
                    },
                    vec![
                        (
                            ProductVariant {
                                id: 1,
                                variant_id: 1,
                                product_id: 1,
                                value: Some(
                                    "50".to_string(),
                                ),
                            },
                            Variant {
                                id: 1,
                                name: "size".to_string(),
                            }
                        ),
                        (
                            ProductVariant {
                                id: 2,
                                variant_id: 1,
                                product_id: 1,
                                value: Some(
                                    "14".to_string(),
                                ),
                            },
                            Variant {
                                id: 1,
                                name: "size".to_string(),
                            }
                        ),
                        (
                            ProductVariant {
                                id: 3,
                                variant_id: 1,
                                product_id: 1,
                                value: Some(
                                    "16".to_string(),
                                ),
                            },
                            Variant {
                                id: 1,
                                name: "size".to_string(),
                            }
                        ),
                        (
                            ProductVariant {
                                id: 4,
                                variant_id: 1,
                                product_id: 1,
                                value: Some(
                                    "18".to_string(),
                                ),
                            },
                            Variant {
                                id: 1,
                                name: "size".to_string(),
                            }
                        ),
                        (
                            ProductVariant {
                                id: 5,
                                variant_id: 2,
                                product_id: 1,
                                value: Some(
                                    "Blue".to_string(),
                                ),
                            },
                            Variant {
                                id: 2,
                                name: "color".to_string(),
                            }
                        )
                    ]
                )
            ).unwrap()
        );

        Ok(())
    });
}

#[test]
#[should_panic(expected = "NotFound")]
fn delete_product_test() {
    use ::shoe_store::schema::products_variants::dsl::products_variants;
    let connection = establish_connection_test();
    connection.execute("PRAGMA foreign_keys = ON").unwrap();
    connection.test_transaction::<_, Error, _>(|| {
        let created_product_id =
            create_product(NewCompleteProduct {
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
            },
            &connection).unwrap();

        delete_product(created_product_id, &connection).unwrap();

        let vec_product_variants = products_variants.load::<ProductVariant>(&connection)?;
        assert_eq!(vec_product_variants, vec![]);
        show_product(created_product_id, &connection).unwrap();

        Ok(())
    });
}