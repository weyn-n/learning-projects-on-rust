use std::fs;

slint::include_modules!();

fn load_counter() -> i32 {
    let content = fs::read_to_string("counter.txt");

    match content {
        Ok(value) => {
            value.trim().parse::<i32>().unwrap_or(0)
        }
        Err(_) => 0,
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;

    let saved_couner = load_counter();
    app.set_counter(saved_couner);

    app.on_save_counter(|value| {
        if let Err(error) = fs::write("counter.txt", value.to_string()) {
            eprintln!("Failed to save counter: {}", error)
        }
    });

    app.run()
}