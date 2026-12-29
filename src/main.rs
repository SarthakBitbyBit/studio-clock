mod app;
mod components;
mod constants;
mod date;
mod firebase;
mod icons;
mod roadmap_engine;
mod stats;
mod storage;
mod types;
mod views;

fn main() {
    yew::Renderer::<app::App>::new().render();
}
