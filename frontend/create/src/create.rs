const API_URL: &str = "http://localhost:9000";

fn create_product(product: FormCompleteProduct, callback: Callback<Response<Json<Result<String, Error>>>>) -> FetchTask {
    let json_product = &json!(product);
	let post_request = Request::post(format!("{}/products", API_URL))
		.header("Content-Type", "application/json")
		.body(Json(json_product))
		.expect("Failed to build request.");

	FetchService::fetch(post_request, callback).expect("failed to start request")
}