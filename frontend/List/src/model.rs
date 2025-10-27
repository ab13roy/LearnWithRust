#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub cost: f64,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductVariant {
    pub id: i32,
    pub variant_id: i32,
    pub product_id: i32,
    pub value: Option<String>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    pub id: i32,
    pub name: String,
}

type ProductList = Vec<(Product, Vec<(ProductVariant, Variant)>)>;