#[cfg(target_arch = "wasm32")]
fn main() {
    leptos::mount::mount_to_body(lockbox_web::app::App);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}
