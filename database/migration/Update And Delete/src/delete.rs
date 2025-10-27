use diesel::sqlite::SqliteConnection;
use anyhow::Result;
use diesel::{QueryDsl, RunQueryDsl};

fn delete_product(id: i32, conn: &SqliteConnection) ->  Result<i32> {
    use ::shoe_store::schema::products::dsl::products;
    diesel::delete(products.find(id))
        .execute(conn)?;

    Ok(id)
}