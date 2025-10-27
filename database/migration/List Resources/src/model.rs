use serde::{Serialize, Deserialize};
use diesel::Queryable;

#[derive(Queryable, Debug, Serialize, Deserialize)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub cost: f64,
    pub active: bool,
}