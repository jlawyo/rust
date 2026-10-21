#![warn(clippy::pedantic)]
use gloo_net::http::Request;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew::suspense::use_future;
use yew::{Callback, Html, InputEvent, TargetCast, function_component, html, use_state};
use serde::Deserialize;

#[component]
fn echofetcher() -> Html {
    let input_value = use_state(|| String::new());
    let response = use_future(|| async {
        Request::get(&format!("/echo?message={}", (*input_value).clone()))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap()
    });

    let oninput = {
        let input_value = input_value.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            input_value.set(input.value());
        })
    };

    html! {
        <div>
            <input {oninput} value={(*input_value).clone()} />
            <p>{ format!("You typed: {}", *input_value) }</p>
            <p>{ format!("Response from server: {}", response.as_ref().map(|r| r.as_str()).unwrap_or("Loading...")) }</p>
        </div>
    }
}
fn main() {
    yew::Renderer::<App>::new().render();
}
