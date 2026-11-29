use leptos::prelude::*;
use leptos::task::spawn_local;
use lockbox_protocol::crypto::VerifyingKey;
use lockbox_protocol::crypto::keys::encode_public_key;

use crate::app::AppState;
use crate::browser::clipboard::Clipboard;
use crate::browser::files::PickedFile;
use crate::flows::ensure_fits;
use crate::remote::RemoteServer;
use crate::uploads::UploadEntry;

#[component]
pub fn UploadScreen() -> impl IntoView {
    let state = expect_context::<AppState>();
    let picked: RwSignal<Option<PickedFile>> = RwSignal::new(None);
    let selected: RwSignal<Vec<VerifyingKey>> = RwSignal::new(Vec::new());
    let generation = RwSignal::new(0u64);
    let include_me = RwSignal::new(true);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let finished: RwSignal<Option<UploadEntry>> = RwSignal::new(None);

    Effect::new(move |_| {
        state.identity.track();
        include_me.set(true);
    });

    let pick = move |event: leptos::ev::Event| {
        generation.update(|count| *count += 1);
        let this_pick = generation.get_untracked();
        picked.set(None);
        let Some(file) = PickedFile::from_event(&event) else {
            return;
        };
        if let Err(error) = ensure_fits(file.size() as u64) {
            message.set(error.to_string());
            return;
        }
        message.set(String::new());
        spawn_local(async move {
            let read = PickedFile::read(&file).await;
            if generation.get_untracked() != this_pick {
                return;
            }
            match read {
                Ok(read) => picked.set(Some(read)),
                Err(error) => message.set(error.to_string()),
            }
        });
    };

    let start = move |_| {
        let Some(identity) = state.identity.get_untracked() else {
            message.set("Load your private key first".to_owned());
            return;
        };
        let Some(file) = picked.get_untracked() else {
            message.set("Choose a file first".to_owned());
            return;
        };
        let contacts = state.contacts.get_untracked();
        let mut recipients: Vec<VerifyingKey> = selected
            .get_untracked()
            .into_iter()
            .filter(|key| {
                contacts
                    .contacts()
                    .iter()
                    .any(|contact| contact.key == *key)
            })
            .collect();
        if include_me.get_untracked() {
            recipients.push(identity.verifying_key());
        }
        if recipients.is_empty() {
            message.set("Choose at least one recipient".to_owned());
            return;
        }

        let server = RemoteServer::new(&state.server_url.get_untracked());
        busy.set(true);
        message.set(String::new());
        finished.set(None);
        spawn_local(async move {
            match server.upload(&identity, &file.bytes, &recipients).await {
                Ok(uploaded) => {
                    let entry = UploadEntry {
                        file_id: uploaded.file_id,
                        file_name: file.name,
                        expires_at: uploaded.expires_at,
                    };
                    state.uploads.update(|list| list.add(entry.clone()));
                    finished.set(Some(entry));
                }
                Err(error) => message.set(error.to_string()),
            }
            busy.set(false);
        });
    };

    let copy = move |_| {
        let Some(id) =
            finished.with_untracked(|entry| entry.as_ref().map(|e| e.file_id.to_string()))
        else {
            return;
        };
        spawn_local(async move {
            if let Err(error) = Clipboard::copy(&id).await {
                message.set(error.to_string());
            }
        });
    };

    view! {
        <section>
            <h2>"Upload"</h2>
            <div>
                <label>"File " <input type="file" on:change=pick /></label>
            </div>
            <fieldset>
                <legend>"Recipients"</legend>
                <label>
                    <input
                        type="checkbox"
                        prop:checked=move || include_me.get()
                        prop:disabled=move || state.identity.with(Option::is_none)
                        on:change=move |event| include_me.set(event_target_checked(&event))
                    />
                    " Me"
                </label>
                <For
                    each=move || state.contacts.with(|book| book.contacts().to_vec())
                    key=|contact| encode_public_key(&contact.key)
                    children=move |contact| {
                        let key = contact.key;
                        view! {
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || selected.with(|keys| keys.contains(&key))
                                    on:change=move |event| {
                                        let on = event_target_checked(&event);
                                        selected
                                            .update(|keys| {
                                                keys.retain(|existing| *existing != key);
                                                if on {
                                                    keys.push(key);
                                                }
                                            });
                                    }
                                />
                                " "
                                {contact.name}
                            </label>
                        }
                    }
                />
            </fieldset>
            <div>
                <button on:click=start prop:disabled=move || busy.get()>
                    {move || if busy.get() { "Uploading" } else { "Encrypt and upload" }}
                </button>
            </div>
            <div class="error">{move || message.get()}</div>
            {move || {
                finished
                    .get()
                    .map(|entry| {
                        let id = entry.file_id.to_string();
                        let countdown = {
                            let entry = entry.clone();
                            move || entry.countdown(state.now.get())
                        };
                        view! {
                            <div>
                                <p>"File id: " <code>{id}</code> " " <button on:click=copy>"Copy"</button></p>
                                <p>"Expires in " {countdown}</p>
                            </div>
                        }
                    })
            }}
        </section>
    }
}
