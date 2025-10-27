type CallbackResponse = Callback<Response<Json<Result<ProductComplete, Error>>>>;

const API_URL: &str = "http://localhost:9400";

fn list_product(id: i32, callback: CallbackResponse) -> FetchTask {
	let request = Request::get(format!("{}/products/{}", API_URL, id))
		.header("Content-Type", "application/json")
		.body(Nothing)
		.expect("Failed to build request.");

	FetchService::fetch(request, callback).expect("failed to start request")
}