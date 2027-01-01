mod api;
mod store;
mod ui;

use dioxus::prelude::*;

fn main() {
    dioxus::launch(ui::App);
}
