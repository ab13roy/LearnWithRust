pub struct Model {
    link: ComponentLink<Self>,
}

impl Component for Model {
    type Message = ();
    type Properties = ();

    fn create(_props: Self::Properties, link: ComponentLink<Self>) -> Self {
        Self {
            link,
        }
    }

    fn update(&mut self, msg: Self::Message) -> ShouldRender {
        true
    }

    fn change(&mut self, _props: Self::Properties) -> ShouldRender {
        false
    }

    fn view(&self) -> Html {
        html! {
            <>
                { self.view_nav() }

                <main>
                    <AppRouter
                        render=AppRouter::render(Self::switch)
                        redirect=AppRouter::redirect(|route: Route| {
                            AppRoute::PageNotFound(Permissive(Some(route.route)))
                        })
                    />
                </main>
            </>
        }
    }
}

// We just need to set up the router here.
impl Model {
    fn view_nav(&self) -> Html {
        let Self {
            ref link,
        } = *self;

        html! { }
    }

    fn switch(route: AppRoute) -> Html {
        match route {
            AppRoute::Product(id) => {
                html! { <ShowProduct product_id=id /> }
            }
            AppRoute::ListProduct => {
                html! { <ListProduct /> }
            }
            AppRoute::PageNotFound(Permissive(route)) => {
                html! { <PageNotFound /> }
            }
        }
    }
}
