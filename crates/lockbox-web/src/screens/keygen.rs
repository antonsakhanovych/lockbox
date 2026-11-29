use leptos::prelude::*;

use crate::browser::download::Download;
use crate::keys::{KeyFiles, generate_key_files};

#[component]
pub fn KeygenScreen() -> impl IntoView {
    let files: RwSignal<Option<KeyFiles>> = RwSignal::new(None);
    let message = RwSignal::new(String::new());

    let generate = move |_| match generate_key_files() {
        Ok(generated) => {
            files.set(Some(generated));
            message.set(String::new());
        }
        Err(error) => message.set(error.to_string()),
    };

    let save_secret = move |_| {
        let saved = files.with(|files| {
            files
                .as_ref()
                .map(|files| Download::save("lockbox.pem", files.secret_pem.as_bytes()))
        });
        if let Some(Err(error)) = saved {
            message.set(error.to_string());
        }
    };

    let save_public = move |_| {
        let saved = files.with(|files| {
            files
                .as_ref()
                .map(|files| Download::save("lockbox.pub.pem", files.public_pem.as_bytes()))
        });
        if let Some(Err(error)) = saved {
            message.set(error.to_string());
        }
    };

    view! {
        <section>
            <h2>"Keygen"</h2>
            <p>
                "Makes a new key pair. Nothing is stored. Download both files and keep the private file to yourself."
            </p>
            <div>
                <button on:click=generate>"Generate keys"</button>
            </div>
            <Show when=move || files.with(Option::is_some)>
                <div>
                    <button on:click=save_secret>"Download private key"</button>
                    <button on:click=save_public>"Download public key"</button>
                </div>
            </Show>
            <div class="error">{move || message.get()}</div>
        </section>
    }
}
