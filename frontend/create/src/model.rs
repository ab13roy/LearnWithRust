#[derive(Serialize, Default, Clone)]
pub struct FormProduct {
    pub id: Option<i64>,
    pub name: String,
    pub cost: f64,
    pub active: bool,
}

#[derive(Serialize, Clone)]
pub struct FormVariant {
    pub id: Option<i64>,
    pub name: String,
}

#[derive(Serialize, Clone)]
pub struct FormVariantValue {
    pub variant: FormVariant,
    pub values: Vec<Option<String>>
}

#[derive(Serialize, Default, Clone)]
pub struct FormCompleteProduct {
    pub product: FormProduct,
    pub variants: Vec<FormVariantValue>
}