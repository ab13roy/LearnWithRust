use yew::callback::Callback;
use yew::services::fetch::{FetchService, FetchTask, Request, Response};

const API_URL: &str = "http://localhost:9000";

fn list_product(callback: Callback<Response<Json<Result<ProductList, Error>>>>) -> FetchTask {
	let request = Request::get(format!("{}/products?limit=10", API_URL))
		.header("Content-Type", "application/json")
		.body(Nothing)
		.expect("Failed to build request.");

	FetchService::fetch(request, callback).expect("failed to start request")
}

type CallbackResponse = Callback<Response<Json<Result<ProductList, Error>>>>;

fn callback_response(link: ComponentLink<Model>) -> CallbackResponse {
	link
		.callback(|response: Response<Json<Result<ProductList, Error>>>| {
			let Json(data) = response.into_body();
			Msg::ReceiveResponse(data)
		})
}