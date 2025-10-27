use yew::callback::Callback;
use yew::services::fetch::{FetchService, FetchTask, Request, Response};
use yew::format::Json;
use serde_json::json;
use serde::Serialize;
use anyhow::Error;
use yew::prelude::{html, InputData, classes, Component, ComponentLink, Html, ShouldRender};

// An enum to list all the available actions
enum Msg {
	UpdateName(String),
	UpdateCost(f64),
	UpdateActive(bool),
	ReceiveResponse(Result<String, anyhow::Error>),
	Submit
}

// The model is where we save our state
struct Model {
    link: ComponentLink<Self>,
	product: FormCompleteProduct,
	fetch_task: Option<FetchTask>,
	result_fetch: String
}

// We need to implement Component to have all the functionalities available
impl Component for Model {
    type Message = Msg;
    type Properties = ();

    fn create(_props: Self::Properties, link: ComponentLink<Self>) -> Self {
        Self {
            link,
			product: FormCompleteProduct::default(),
			fetch_task: None,
			result_fetch: "".to_string()
        }
    }

    fn update(&mut self, msg: Self::Message) -> ShouldRender {
        match msg {
            Msg::Submit => {
				let callback =
                    self.link
                        .callback(|response: Response<Json<Result<String, anyhow::Error>>>| {
                            let Json(data) = response.into_body();
                            Msg::ReceiveResponse(data)
                        });
				self.fetch_task = Some(create_product(self.product.clone(), callback));
            },
			Msg::UpdateActive(active) => self.product.product.active = active,
			Msg::UpdateCost(cost) => self.product.product.cost = cost,
			Msg::UpdateName(name) => self.product.product.name = name,
			Msg::ReceiveResponse(result) => {
				match result {
					Ok(ok_result) => self.result_fetch = ok_result,
					Err(error) => self.result_fetch = error.to_string()
				}
			}
        }
		true
    }

    fn change(&mut self, _props: Self::Properties) -> ShouldRender {
        false
    }

    // Our presentation layer
    fn view(&self) -> Html {
        html! {
            <div class={classes!("container")}>
                <div class={classes!("card", "mb-3", "row", "col-lg-3")}>
                    <h5 class={classes!("card-header")}>
                        { "Product" }
                    </h5>
                    <div class={classes!("card-body")}>
                        <form>
                            <label class={classes!("form-label")} for="product-name">
                                { "Name" }
                            </label>
                            <input
                                id="product-name"
                                class={classes!("form-control")}
                                placeholder="Name"
                                value={self.product.product.name.clone()}
                                oninput={self.link.callback(|e: InputData| Msg::UpdateName(e.value))}
                            />
                            <label class={classes!("form-label")} for="product-cost">
                                { "Cost" }
                            </label>
                            <input
                                id="product-cost"
                                class={classes!("form-control")}
                                placeholder="Cost"
                                value={self.product.product.cost.to_string()}
                                oninput={self.link.callback(|e: InputData| {
                                    let cost = e.value.parse::<f64>().expect("Not a number");
                                    Msg::UpdateCost(cost)
                                })}
                            />
                            <div class={classes!("form-check")}>
                                <input
                                    id="product-active"
                                    class={classes!("form-check-input")}
                                    type="checkbox"
                                    checked={self.product.product.active}
                                    oninput={self.link.callback(|e: InputData| {
                                        let active = e.value.parse::<bool>().expect("Not a boolean");
                                        Msg::UpdateActive(active)
                                    })}
                                />
                                <label class={classes!("form-check-label")} for="product-active">
                                    { "Active" }
                                </label>
                            </div>
                            <button
                                class={classes!("btn", "btn-primary")}
                                onclick=self.link.callback(|_| Msg::Submit)>{ "Save" }
                            </button>
                        </form>
                    </div>
                </div>
            </div>
        }
    }
}

fn main() {
    yew::start_app::<Model>();
}
