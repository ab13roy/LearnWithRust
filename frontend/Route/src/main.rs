enum Msg {
	ShowProduct(i32),
	ReceiveResponse(Result<ProductList, Error>)
}

struct ListProduct {
    link: ComponentLink<Self>,
	products: ProductList,
	fetch_task: Option<FetchTask>,
	result_fetch: String
}

impl Component for ListProduct {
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
	        Msg::ShowProduct(id) => (),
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
									<th scope="col">{"Actions"}</th>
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

pub mod product_show;
use self::product_show::ShowProduct;

impl ListProduct {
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
				<td>
                    <AppAnchor classes="card-footer-item" route=AppRoute::Product(product.id)>
                        { "Show" }
                    </AppAnchor>
				</td>
			</tr>
		}
	}
}

fn main() {
    yew::start_app::<Model>();
}

