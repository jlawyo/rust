#![warn(clippy::pedantic)]

#[cfg(not(target_arch = "wasm32"))]
use config::{Config, Environment};
#[cfg(not(target_arch = "wasm32"))]
use hello_cargo::app_with_file_dir;

#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use axum::serve;
    use utoipa_scalar::{Scalar, Servable};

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
    let (app, doc) = app_with_file_dir(file_dir);
    let app = app.merge(Scalar::with_url("/docs", doc));
    let listener: tokio::net::TcpListener =
        tokio::net::TcpListener::bind((host.as_str(), port)).await?;
    println!("Listening on {}", listener.local_addr()?);
    serve(listener, app).await?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub mod wasm {

    pub fn start_app() {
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

#[cfg(target_arch = "wasm32")]
fn main() {
    wasm::start_app();
}
