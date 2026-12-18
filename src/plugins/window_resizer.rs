use x11rb::{connection::Connection, protocol::xproto::{ChangeWindowAttributesAux, ConfigureWindowAux, ConnectionExt, InputFocus, Screen, Window}, rust_connection::RustConnection};

use crate::mywm::Config;

pub fn resize(windows: &[Window], screen: &Screen, conn: &impl Connection, conf: &Config) -> Result<(), Box<dyn std::error::Error>> {
    if windows.is_empty() {
        return Ok(());
    }

    let count = windows.len() as u16;

    let slot_width = screen.width_in_pixels / count;
    let screen_height = screen.height_in_pixels;

    let win_width = slot_width.saturating_sub(2 * conf.gap as u16).max(1);
    let win_height = screen_height.saturating_sub(2 * conf.gap as u16).max(1);

    for (i, &window) in windows.iter().enumerate() {
        let x = (i as i32) * (slot_width as i32);

        let configure = ConfigureWindowAux::new()
            .x(x as i32 + conf.gap)
            .y(0 + conf.gap)
            .width(win_width as u32)
            .height(win_height as u32);

        conn.configure_window(window, &configure)?;

        let color = &ChangeWindowAttributesAux::new().border_pixel(conf.color);
        conn.change_window_attributes(window, color)?;
    }

    conn.flush()?;
    Ok(())
}
