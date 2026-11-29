use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::{AppState, Tab};
use crate::browser::clipboard::Clipboard;

#[component]
pub fn MyUploadsScreen() -> impl IntoView {
    let state = expect_context::<AppState>();
    let message = RwSignal::new(String::new());

    view! {
        <section>
            <h2>"My uploads"</h2>
            <p>
                "A local copy of the uploads made from this browser, so you do not have to remember the ids. A row disappears when its file expires."
            </p>
            <div class="error">{move || message.get()}</div>
            <Show when=move || state.uploads.with(|list| list.entries().is_empty())>
                <p>"No uploads yet"</p>
            </Show>
            <table>
                <tbody>
                    <For
                        each=move || state.uploads.with(|list| list.entries().to_vec())
                        key=|entry| entry.file_id.to_string()
                        children=move |entry| {
                            let file_id = entry.file_id;
                            let id_text = file_id.to_string();
                            let copy_text = id_text.clone();
                            let countdown = {
                                let entry = entry.clone();
                                move || entry.countdown(state.now.get())
                            };
                            view! {
                                <tr>
                                    <td>{entry.file_name}</td>
                                    <td>
                                        <code>{id_text}</code>
                                    </td>
                                    <td>{countdown}</td>
                                    <td>
                                        <button on:click=move |_| {
                                            let text = copy_text.clone();
                                            spawn_local(async move {
                                                if let Err(error) = Clipboard::copy(&text).await {
                                                    message.set(error.to_string());
                                                }
                                            });
                                        }>"Copy"</button>
                                        <button on:click=move |_| {
                                            state.fetch_id.set(file_id.to_string());
                                            state.tab.set(Tab::Fetch);
                                        }>"Fetch"</button>
                                        <button on:click=move |_| {
                                            state.delete_id.set(file_id.to_string());
                                            state.tab.set(Tab::Delete);
                                        }>"Delete"</button>
                                        <button on:click=move |_| {
                                            state.uploads.update(|list| list.remove(file_id))
                                        }>"Remove"</button>
                                    </td>
                                </tr>
                            }
                        }
                    />
                </tbody>
            </table>
        </section>
    }
}
