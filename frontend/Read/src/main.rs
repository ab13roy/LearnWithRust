enum Msg {
	ReceiveResponse(Result<ProductComplete, Error>)
}

struct Model {
    link: ComponentLink<Self>,
	product: ProductComplete,
	fetch_task: Option<FetchTask>,
	result_fetch: String
}

use yew::web_sys::UrlSearchParams;

impl Component for Model {
    type Message = Msg;
    type Properties = ();

    // We need to get the id from the Url to send it to our endpoint
    // This way we can get the product from the backend endpoint
    fn create(_props: Self::Properties, link: ComponentLink<Self>) -> Self {
		let search =
			yew::web_sys::window()
				.expect("no global `window` exists")
				.location()
				.search()
				.expect("no search in location window");

		let result_id =
			UrlSearchParams::new_with_str(&search)
				.expect("no query params")
				.get("id");

        if let Some(raw_id) = result_id {
            let id = raw_id.parse::<i32>().expect("can't parse id");

            Self {
                link: link.clone(),
                product: ProductComplete::default(),
                fetch_task: Some(list_product(id, callback_response(link))),
                result_fetch: "".to_string()
            }
        } else {
            Self {
                link: link.clone(),
                product: ProductComplete::default(),
                fetch_task: None,
                result_fetch: "".to_string()
            }
        }

	}

    fn update(&mut self, msg: Self::Message) -> ShouldRender {
        match msg {
			Msg::ReceiveResponse(result) => {
				match result {
					Ok(product) => self.product = product,
					Err(error) => self.result_fetch = error.to_string()
				}
			}
        }
		true
    }

    fn change(&mut self, _props: Self::Properties) -> ShouldRender {
        false
    }

    fn view(&self) -> Html {
		let product = self.product.0.clone();
        if self.fetch_task.is_none() {
            html! {
                <div class={classes!("container")}>
                    <a class={classes!("btn", "btn-primary")} href="/?id=1">
                        { "Show Product" }
                    </a>
                </div>
            }
        } else {
            html! {
                <div class={classes!("container")}>
                    <div class={classes!("card")}>
                        <h5 class={classes!("card-header")}>
                            { "Product" }
                        </h5>
                        <div class={classes!("card-body")}>
                            <ul class={classes!("list-group", "list-group-flush")}>
                                <li class={classes!("list-group-item")}>
                                    <b>{"Id: "}</b>
                                    { product.id }
                                </li>
                                <li class={classes!("list-group-item")}>
                                    <b>{"Name: "}</b>
                                    { product.name }
                                </li>
                                <li class={classes!("list-group-item")}>
                                    <b>{"Cost: "}</b>
                                    { product.cost }
                                </li>
                                <li class={classes!("list-group-item")}>
                                    <b>{"Active: "}</b>
                                    { product.active }
                                </li>
                                <li class={classes!("list-group-item")}>
                                    <b>{"Variants"}</b>
                                    <table class=classes!("table")>
                                        <thead>
                                            <tr>
                                                <th>{ "id" }</th>
                                                <th>{ "Name" }</th>
                                                <th>{ "Value" }</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            { for self.product.1.iter().map(|variant| self.view_variants(variant.clone()) ) }
                                        </tbody>
                                    </table>
                                </li>
                            </ul>
                        </div>
                    </div>
                </div>
            }
        }
	}
}

impl Model {
	fn view_variants(&self, variant: (ProductVariant, Variant)) -> Html {
		if let Some(value) = variant.0.value {
			html! {
				<tr>
					<td>
						{ variant.0.id }
					</td>
					<td>
						{ variant.1.name }
					</td>
					<td>
						{ value }
					</td>
				</tr>
			}
		} else {
			html! { }
		}
	}
}

fn main() {
    yew::start_app::<Model>();
}
