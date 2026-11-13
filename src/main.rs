#![warn(clippy::pedantic)]
<<<<<<< HEAD

#[cfg(not(target_arch = "wasm32"))]
=======
mod yew;
use axum::serve;
use config::{Config, Environment};
use hello_cargo::app_with_file_dir;
use std::path::Path;
use utoipa_scalar::{Scalar, Servable};


>>>>>>> 8f455fc (Host and Port configuration)
#[tokio::main]
async fn main() {
    use axum::serve;
    use hello_cargo::app;
    use std::net::SocketAddr;
    use utoipa_scalar::{Scalar, Servable};

<<<<<<< HEAD
    let (app, doc): (axum::Router, utoipa::openapi::OpenApi) = app();
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
=======
    let settings = Config::builder()
        .set_default("host", "127.0.0.1")
        .unwrap()
        .set_default("port", 3000)
        .unwrap()
        .set_default("file_dir", "files")
        .unwrap()
        .add_source(
            Environment::default()
                .try_parsing(true)
                .convert_case(config::Case::Lower),
        )
        .build()
        .unwrap();
    let host = settings.get_string("host").unwrap();
    let port = settings.get::<u16>("port").unwrap();
    let file_dir = settings.get_string("file_dir").unwrap();

    let listener = tokio::net::TcpListener::bind((host.as_str(), port))
        .await
        .unwrap();
    println!("Listening on {}", listener.local_addr().unwrap());
    let (app, doc) = app_with_file_dir(file_dir);
>>>>>>> 8f455fc (Host and Port configuration)
    let app = app.merge(Scalar::with_url("/docs", doc));
    let listener = tokio::net::TcpListener::bind((settings.host.as_str(), settings.port)).await?;
    println!("Listening on {}", listener.local_addr()?);
    serve(listener, app).await?;
    Ok(())
}

<<<<<<< HEAD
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
=======
>>>>>>> 8f455fc (Host and Port configuration)
