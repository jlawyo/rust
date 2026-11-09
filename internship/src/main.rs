use web_sys::HtmlInputElement;
use yew::{  function_component, html, use_state, Callback, Html, InputEvent, TargetCast };

#[function_component(App)]
fn app() -> Html {

    let text_state = use_state(|| String::new());


    let oninput = {
        let text_state = text_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(input) = e.target_dyn_into::<HtmlInputElement>() {
                text_state.set(input.value());
            }
        })
    };

    html! {
        <div>
            <label for="my-input">{ "Enter text: " }</label>
            <input
                id="my-input"
                type="text"
                placeholder="Type something..."
                value={(*text_state).clone()}
                {oninput}
            />
            <p>{ format!("You typed: {}", *text_state) }</p>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
