#![warn(clippy::pedantic)]

#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() {
    use axum::serve;
    use hello_cargo::app;
    use std::net::SocketAddr;
    use utoipa_scalar::{Scalar, Servable};

    let (app, doc): (axum::Router, utoipa::openapi::OpenApi) = app();
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    let app = app.merge(Scalar::with_url("/docs", doc));
    println!("API is on http://localhost:3000/docs");
    serve(listener, app).await.unwrap();
}

#[cfg(target_arch = "wasm32")]
pub mod wasm {

    fn main() {
        let document = web_sys::window().unwrap().document().unwrap();
        let root = document.get_element_by_id("app").unwrap();
        yew::Renderer::<App>::with_root(root).render();
    }

    use gloo_net::http::Request;

    use yew::prelude::*;

    #[component]
    fn App() -> Html {
        let input = use_state(|| String::from("Hello, world!"));
        let response = use_state(|| String::from("Click Fetch to call the echo API."));

        let oninput = {
            let input = input.clone();
            Callback::from(move |event: InputEvent| {
                let element: web_sys::HtmlInputElement = event.target_unchecked_into();
                input.set(element.value());
            })
        };

        let request = {
            let input = input.clone();
            let response = response.clone();
            Callback::from(move |_| {
                let input = input.clone();
                let response = response.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let result = Request::get("/echo")
                        .query([("text", input.as_str())])
                        .send()
                        .await;

                    match result {
                        Ok(result) => match result.text().await {
                            Ok(text) => response.set(text),
                            Err(error) => response.set(format!("Response error: {error}")),
                        },
                        Err(error) => response.set(format!("Request error: {error}")),
                    }
                });
            })
        };

        html! {
            <main>
                <h1>{ "Echo Text" }</h1>
                <input value={(*input).clone()} {oninput} />
                <button onclick={request}>{ "Fetch echo" }</button>
                <p>{ response.as_str() }</p>
            </main>
        }
    }
}
