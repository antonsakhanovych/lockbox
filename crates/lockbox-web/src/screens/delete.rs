use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::AppState;
use crate::flows::parse_file_id;
use crate::remote::RemoteServer;

#[component]
pub fn DeleteScreen() -> impl IntoView {
    let state = expect_context::<AppState>();
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let deleted = RwSignal::new(String::new());

    let start = move |_| {
        deleted.set(String::new());
        let Some(key) = state.identity.get_untracked() else {
            message.set("Load your private key first".to_owned());
            return;
        };
        let file_id = match parse_file_id(&state.delete_id.get_untracked()) {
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
            match server.delete(&key, file_id).await {
                Ok(()) => {
                    state.uploads.update(|list| list.remove(file_id));
                    deleted.set(format!("Deleted {file_id}"));
                }
                Err(error) => message.set(error.to_string()),
            }
            busy.set(false);
        });
    };

    view! {
        <section>
            <h2>"Delete"</h2>
            <p>"Only the owner key can delete a file."</p>
            <div>
                <label>
                    "File id "
                    <input
                        type="text"
                        prop:value=move || state.delete_id.get()
                        on:input=move |event| state.delete_id.set(event_target_value(&event))
                    />
                </label>
            </div>
            <div>
                <button on:click=start prop:disabled=move || busy.get()>
                    {move || if busy.get() { "Deleting" } else { "Delete file" }}
                </button>
            </div>
            <div class="error">{move || message.get()}</div>
            <div>{move || deleted.get()}</div>
        </section>
    }
}
