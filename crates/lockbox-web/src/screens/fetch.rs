use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::AppState;
use crate::browser::download::Download;
use crate::flows::parse_file_id;
use crate::remote::RemoteServer;

#[component]
pub fn FetchScreen() -> impl IntoView {
    let state = expect_context::<AppState>();
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let saved = RwSignal::new(String::new());

    let start = move |_| {
        saved.set(String::new());
        let Some(key) = state.identity.get_untracked() else {
            message.set("Load your private key first".to_owned());
            return;
        };
        let file_id = match parse_file_id(&state.fetch_id.get_untracked()) {
            Ok(file_id) => file_id,
            Err(error) => {
                message.set(error.to_string());
                return;
            }
        };

        let server = RemoteServer::new(&state.server_url.get_untracked());
        busy.set(true);
        message.set(String::new());
        spawn_local(async move {
            match server.fetch(&key, file_id).await {
                Ok(bytes) => {
                    let name = format!("lockbox-{file_id}");
                    match Download::save(&name, &bytes) {
                        Ok(()) => saved.set(format!("Saved {name}")),
                        Err(error) => message.set(error.to_string()),
                    }
                }
                Err(error) => message.set(error.to_string()),
            }
            busy.set(false);
        });
    };

    view! {
        <section>
            <h2>"Fetch"</h2>
            <div>
                <label>
                    "File id "
                    <input
                        type="text"
                        prop:value=move || state.fetch_id.get()
                        on:input=move |event| state.fetch_id.set(event_target_value(&event))
                    />
                </label>
            </div>
            <div>
                <button on:click=start prop:disabled=move || busy.get()>
                    {move || if busy.get() { "Fetching" } else { "Fetch and decrypt" }}
                </button>
            </div>
            <div class="error">{move || message.get()}</div>
            <div>{move || saved.get()}</div>
        </section>
    }
}
