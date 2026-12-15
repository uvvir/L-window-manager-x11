use x11rb::{connection::Connection, protocol::xproto::{ConfigureWindowAux, ConnectionExt, InputFocus, Screen, Window}, rust_connection::RustConnection};

pub fn resize(windows: &[Window], screen: &Screen, conn: &impl Connection) -> Result<(), Box<dyn std::error::Error>> {
    if windows.is_empty() {
        return Ok(());
    }

    let count = windows.len() as u16;

    let c_width = screen.width_in_pixels / count;
    let height = screen.height_in_pixels;

    for (i, &window) in windows.iter().enumerate() {
        let x = i as u16 * c_width;

        let configure = ConfigureWindowAux::new()
            .x(x as i32)
            .y(0)
            .width(c_width as u32)
            .height(height as u32);

        conn.configure_window(window, &configure)?;
        conn.set_input_focus(InputFocus::POINTER_ROOT, window, x11rb::CURRENT_TIME)?;
    }

    conn.flush()?;
    Ok(())
}
