// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;

    let ui_handle_inc = ui.as_weak();
    let ui_handle_dec = ui.as_weak();

    ui.on_request_increase_value(move || {
        let ui = ui_handle_inc.unwrap();
        ui.set_counter(ui.get_counter() + 1);
    });

    ui.on_request_decrease_value(move || {
        let ui = ui_handle_dec.unwrap();
        ui.set_counter(ui.get_counter() - 1);
    });

    ui.run()?;

    Ok(())
}
