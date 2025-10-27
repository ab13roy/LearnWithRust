use diesel::sqlite::SqliteConnection;
use diesel::result::Error;
use diesel::{RunQueryDsl, QueryDsl, BelongingToDsl};
use ::shoe_store::models::{Product, ProductVariant, Variant};

fn show_product(id: i32, conn: &SqliteConnection) -> Result<Product, Error> {
    use ::shoe_store::schema::products::dsl::products;

    products
        .find(id)
        .first(conn)
}

fn show_product2(id: i32, conn: &SqliteConnection) -> Result<(Product, Vec<(ProductVariant, Variant)>), Error> {
    use ::shoe_store::schema::products::dsl::products;
    use ::shoe_store::schema::variants::dsl::variants;

    let product_result =
        products
            .find(id)
            .get_result::<Product>(conn)?;

    let variants_result =
        ProductVariant::belonging_to(&product_result)
            .inner_join(variants)
            .load::<(ProductVariant, Variant)>(conn)?;

    Ok((product_result, variants_result))
}