use leptos::prelude::*;
use leptos::task::spawn_local;
use lockbox_protocol::crypto::keys::encode_public_key;

use crate::app::AppState;
use crate::browser::files::PickedFile;

#[component]
pub fn ContactsScreen() -> impl IntoView {
    let state = expect_context::<AppState>();
    let name = RwSignal::new(String::new());
    let key_text = RwSignal::new(String::new());
    let message = RwSignal::new(String::new());

    let import = move |event: leptos::ev::Event| {
        let Some(file) = PickedFile::from_event(&event) else {
            return;
        };
        spawn_local(async move {
            match PickedFile::read_text(&file).await {
                Ok(text) => key_text.set(text),
                Err(error) => message.set(error.to_string()),
            }
        });
    };

    let add = move |_| {
        let mut book = state.contacts.get_untracked();
        match book.add(&name.get_untracked(), &key_text.get_untracked()) {
            Ok(()) => {
                state.contacts.set(book);
                name.set(String::new());
                key_text.set(String::new());
                message.set(String::new());
            }
            Err(error) => message.set(error.to_string()),
        }
    };

    view! {
        <section>
            <h2>"Contacts"</h2>
            <div>
                <label>"Name " <input type="text" prop:value=move || name.get() on:input=move |event| name.set(event_target_value(&event)) /></label>
            </div>
            <div>
                <label>
                    "Public key "
                    <textarea
                        rows="4"
                        prop:value=move || key_text.get()
                        on:input=move |event| key_text.set(event_target_value(&event))
                    ></textarea>
                </label>
            </div>
            <div>
                <label>"Or import a public key file " <input type="file" on:change=import /></label>
            </div>
            <div>
                <button on:click=add>"Add contact"</button>
            </div>
            <div class="error">{move || message.get()}</div>
            <Show when=move || state.contacts.with(|book| book.contacts().is_empty())>
                <p>"No contacts yet"</p>
            </Show>
            <table>
                <tbody>
                    <For
                        each=move || state.contacts.with(|book| book.contacts().to_vec())
                        key=|contact| encode_public_key(&contact.key)
                        children=move |contact| {
                            let key = contact.key;
                            let rename = move |event| {
                                let mut book = state.contacts.get_untracked();
                                match book.rename(&key, &event_target_value(&event)) {
                                    Ok(()) => {
                                        state.contacts.set(book);
                                        message.set(String::new());
                                    }
                                    Err(error) => message.set(error.to_string()),
                                }
                            };
                            view! {
                                <tr>
                                    <td>
                                        <input
                                            type="text"
                                            prop:value=move || {
                                                state
                                                    .contacts
                                                    .with(|book| {
                                                        book.contacts()
                                                            .iter()
                                                            .find(|contact| contact.key == key)
                                                            .map(|contact| contact.name.clone())
                                                            .unwrap_or_default()
                                                    })
                                            }
                                            on:change=rename
                                        />
                                    </td>
                                    <td>
                                        <code>{encode_public_key(&key)}</code>
                                    </td>
                                    <td>
                                        <button on:click=move |_| {
                                            state.contacts.update(|book| book.remove(&key))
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
