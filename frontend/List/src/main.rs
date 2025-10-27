
use yew::callback::Callback;
use yew::services::fetch::{FetchService, FetchTask, Request, Response};
use yew::format::{Json, Nothing};
use serde_json::json;
use serde::{Serialize, Deserialize};
use anyhow::Error;
use yew::prelude::{html, InputData, classes, Component, ComponentLink, Html, ShouldRender};

// This is the enum with the actions available as values
enum Msg {
	EditProduct(i32),
	DeleteProduct(i32),
	ReceiveResponse(Result<ProductList, Error>)
}

struct Model {
    link: ComponentLink<Self>,
	products: ProductList,
	fetch_task: Option<FetchTask>,
	result_fetch: String
}

impl Component for Model {
    type Message = Msg;
    type Properties = ();

    fn create(_props: Self::Properties, link: ComponentLink<Self>) -> Self {
		Self {
            link: link.clone(),
			products: ProductList::default(),
			fetch_task: Some(list_product(callback_response(link))),
			result_fetch: "".to_string()
		}
	}

    fn update(&mut self, msg: Self::Message) -> ShouldRender {
        match msg {
			Msg::ReceiveResponse(result) => {
				match result {
					Ok(products) => self.products = products,
					Err(error) => self.result_fetch = error.to_string()
				}
			},
	        Msg::EditProduct(id) => (),
	        Msg::DeleteProduct(id) => (),
        }
		true
    }

    fn change(&mut self, _props: Self::Properties) -> ShouldRender {
        false
    }

    fn view(&self) -> Html {
        html! {
            <div class={classes!("container")}>
                <div class={classes!("card")}>
                    <h5 class={classes!("card-header")}>
                        { "Products" }
                    </h5>
                    <div class={classes!("card-body")}>
						<table class={classes!("table")}>
							<thead>
								<tr>
									<th scope="col">{"Id"}</th>
									<th scope="col">{"Name"}</th>
									<th scope="col">{"Cost"}</th>
									<th scope="col">{"Active"}</th>
								</tr>
							</thead>
							<tbody>
								{ for self.products.iter().map(|product| self.view_table_details(product.0.clone()) ) }
							</tbody>
						</table>
					</div>
				</div>
			</div>
		}
	}
}

// We are creating a function to handle the internals from the data table
impl Model {
	fn view_table_details(&self, product: Product) -> Html {
		html! {
			<tr>
				<td>
					{ product.id }
				</td>
				<td>
					{ product.name }
				</td>
				<td>
					{ product.cost }
				</td>
				<td>
					{ product.active }
				</td>
			</tr>
		}
	}
}

fn main() {
    yew::start_app::<Model>();
}


