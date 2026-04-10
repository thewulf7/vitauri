use vitauri::{App, DemoFrontend};

fn main() {
    let app = App::new("Vitauri", DemoFrontend::bundle())
        .register_command("system:ping", |_| "pong from Vitauri".to_string())
        .register_command("app:version", |_| env!("CARGO_PKG_VERSION").to_string());

    if let Err(error) = app.run() {
        eprintln!("vitauri failed: {error}");
        std::process::exit(1);
    }
}
