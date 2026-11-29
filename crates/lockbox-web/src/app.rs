use gloo_timers::callback::Interval;
use leptos::prelude::*;
use leptos::task::spawn_local;
use lockbox_protocol::crypto::SigningKey;
use lockbox_protocol::crypto::keys::encode_public_key;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use web_sys::StorageEvent;
use zeroize::Zeroizing;

use crate::browser::clock::now_secs;
use crate::browser::files::PickedFile;
use crate::browser::storage::LocalStore;
use crate::contacts::ContactBook;
use crate::keys::load_identity;
use crate::screens::contacts::ContactsScreen;
use crate::screens::delete::DeleteScreen;
use crate::screens::fetch::FetchScreen;
use crate::screens::keygen::KeygenScreen;
use crate::screens::upload::UploadScreen;
use crate::screens::uploads::MyUploadsScreen;
use crate::uploads::UploadList;

const SERVER_KEY: &str = "lockbox.server_url";
const CONTACTS_KEY: &str = "lockbox.contacts";
const UPLOADS_KEY: &str = "lockbox.uploads";
const DEFAULT_SERVER: &str = "ws://127.0.0.1:5626";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Upload,
    Fetch,
    Delete,
    MyUploads,
    Contacts,
    Keygen,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Upload,
        Tab::Fetch,
        Tab::Delete,
        Tab::MyUploads,
        Tab::Contacts,
        Tab::Keygen,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Upload => "Upload",
            Tab::Fetch => "Fetch",
            Tab::Delete => "Delete",
            Tab::MyUploads => "My uploads",
            Tab::Contacts => "Contacts",
            Tab::Keygen => "Keygen",
        }
    }
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub identity: RwSignal<Option<SigningKey>>,
    pub server_url: RwSignal<String>,
    pub contacts: RwSignal<ContactBook>,
    pub uploads: RwSignal<UploadList>,
    pub now: RwSignal<u64>,
    pub tab: RwSignal<Tab>,
    pub fetch_id: RwSignal<String>,
    pub delete_id: RwSignal<String>,
}

impl AppState {
    fn load() -> Self {
        let now = now_secs();
        let stored = |key: &str| LocalStore::read(key).ok().flatten().unwrap_or_default();
        let server_url = LocalStore::read(SERVER_KEY)
            .ok()
            .flatten()
            .unwrap_or_else(|| DEFAULT_SERVER.to_owned());

        Self {
            identity: RwSignal::new(None),
            server_url: RwSignal::new(server_url),
            contacts: RwSignal::new(ContactBook::from_json(&stored(CONTACTS_KEY))),
            uploads: RwSignal::new(UploadList::from_json(&stored(UPLOADS_KEY), now)),
            now: RwSignal::new(now),
            tab: RwSignal::new(Tab::Upload),
            fetch_id: RwSignal::new(String::new()),
            delete_id: RwSignal::new(String::new()),
        }
    }

    fn persist(self) {
        Effect::new(move |_| {
            let _ = LocalStore::write(SERVER_KEY, &self.server_url.get());
        });
        Effect::new(move |_| {
            let _ = LocalStore::write(CONTACTS_KEY, &self.contacts.with(ContactBook::to_json));
        });
        Effect::new(move |_| {
            let _ = LocalStore::write(UPLOADS_KEY, &self.uploads.with(UploadList::to_json));
        });
    }

    fn follow_other_tabs(self) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let handler = Closure::<dyn FnMut(StorageEvent)>::new(move |event: StorageEvent| {
            let value = event.new_value().unwrap_or_default();
            match event.key().as_deref() {
                Some(CONTACTS_KEY) => self.contacts.set(ContactBook::from_json(&value)),
                Some(UPLOADS_KEY) => self.uploads.set(UploadList::from_json(&value, now_secs())),
                _ => {}
            }
        });
        let _ =
            window.add_event_listener_with_callback("storage", handler.as_ref().unchecked_ref());
        handler.forget();
    }

    fn start_clock(self) {
        Interval::new(1000, move || {
            let now = now_secs();
            self.now.set(now);
            let mut list = self.uploads.get_untracked();
            if list.prune(now) {
                self.uploads.set(list);
            }
        })
        .forget();
    }
}

#[component]
fn KeyPicker() -> impl IntoView {
    let state = expect_context::<AppState>();
    let error = RwSignal::new(String::new());

    let on_change = move |event: leptos::ev::Event| {
        let Some(file) = PickedFile::from_event(&event) else {
            return;
        };
        spawn_local(async move {
            let loaded = match PickedFile::read_text(&file).await {
                Ok(text) => load_identity(&Zeroizing::new(text)).map_err(|error| error.to_string()),
                Err(error) => Err(error.to_string()),
            };
            match loaded {
                Ok(key) => {
                    state.identity.set(Some(key));
                    error.set(String::new());
                }
                Err(message) => {
                    state.identity.set(None);
                    error.set(message);
                }
            }
        });
    };

    view! {
        <div class="key-picker">
            <label>"Private key file " <input type="file" on:change=on_change /></label>
            <div>
                {move || {
                    match state
                        .identity
                        .with(|key| key.as_ref().map(|key| encode_public_key(&key.verifying_key())))
                    {
                        Some(public) => view! { "Loaded key: " <code>{public}</code> }.into_any(),
                        None => view! { "No key loaded" }.into_any(),
                    }
                }}
            </div>
            <div class="error">{move || error.get()}</div>
        </div>
    }
}

#[component]
fn ServerField() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <label>
            "Server "
            <input
                type="text"
                prop:value=move || state.server_url.get()
                on:input=move |event| state.server_url.set(event_target_value(&event))
            />
        </label>
    }
}

#[component]
pub fn App() -> impl IntoView {
    let state = AppState::load();
    provide_context(state);
    state.persist();
    state.follow_other_tabs();
    state.start_clock();

    view! {
        <header>
            <h1>"Lockbox"</h1>
            <KeyPicker />
            <ServerField />
        </header>
        <nav>
            {Tab::ALL
                .into_iter()
                .map(|tab| {
                    view! {
                        <button
                            class:active=move || state.tab.get() == tab
                            on:click=move |_| state.tab.set(tab)
                        >
                            {tab.label()}
                        </button>
                    }
                })
                .collect_view()}
        </nav>
        <main>
            {move || match state.tab.get() {
                Tab::Upload => view! { <UploadScreen /> }.into_any(),
                Tab::Fetch => view! { <FetchScreen /> }.into_any(),
                Tab::Delete => view! { <DeleteScreen /> }.into_any(),
                Tab::MyUploads => view! { <MyUploadsScreen /> }.into_any(),
                Tab::Contacts => view! { <ContactsScreen /> }.into_any(),
                Tab::Keygen => view! { <KeygenScreen /> }.into_any(),
            }}
        </main>
    }
}
