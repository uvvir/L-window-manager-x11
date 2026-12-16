use x11rb::connection::Connection;
use x11rb::protocol::{Event, xproto::*};
use x11rb::rust_connection::RustConnection;

use std::collections::HashMap;
use std::error::Error;

use crate::plugins::window_resizer::{self, resize};

// new will connect to the X server and create a new wm instance
// init will instruct the X server that we want to listen to some events
// run will be our infinite loop that listens for X server events

pub enum ConfAction {
    SwitchWorkspaces
}

pub struct Config {
    pub keybinds: HashMap<Keycode, ConfAction>,
    pub gap: i32,
    pub color: u32,
}

pub struct Mywm {
    conn: RustConnection,
    screen_num: usize,
    windows: Vec<Window>,
    conf: Config
}

impl Mywm {
    pub fn screen(&self) -> &Screen {
        &self.conn.setup().roots[self.screen_num]
    }

    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (conn, screen_num) = x11rb::connect(None)?;

        Ok(Mywm {
            conn,
            screen_num,
            windows: Vec::new(),
            conf: {
                Config { keybinds: HashMap::new(), gap: 2, color: 0xFFFFFF }
            }
        })
    }

    pub fn init(&self) -> Result<(), Box<dyn std::error::Error>> {
        let screen = self.screen();

        let change = &ChangeWindowAttributesAux::new().event_mask(
            EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT
        );

        self.conn.change_window_attributes(screen.root, change)?.check()?;

        self.conn.flush()?;

        println!("Subscribed to SUBSTRUCTURE_NOTIFY and SUBSTRUCTURE_REDIRECT successfully.");

        Ok(())
    }

    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>>{
        println!("Listening for events.");

        loop {
            let event = self.conn.wait_for_event()?;

            match event {
                Event::ConfigureRequest(e) => {
                    if self.windows.contains(&e.window) {
                        resize(&self.windows, &self.screen(), &self.conn, &self.conf)?;
                    } else {
                        let aux = &ConfigureWindowAux::from_configure_request(&e);
                        self.conn.configure_window(e.window, aux)?;
                    }
                    println!("A window have requested and recieved its configuration");
                },
                Event::DestroyNotify(e) => {
                    self.windows.retain(|&w| w != e.window);
                    resize(&self.windows, &self.screen(), &self.conn, &self.conf)?;
                    println!("A window have been destroyed - Amount of current windows: {}", self.windows.len());
                }
                Event::MapRequest(e) => {
                    self.conn.map_window(e.window)?;
                    self.conn.flush()?;
                    self.conn.set_input_focus(InputFocus::POINTER_ROOT, e.window, x11rb::CURRENT_TIME)?;

                    println!("A window have requested and recieved its map");

                    self.windows.push(e.window);
                    resize(&self.windows, &self.screen(), &self.conn, &self.conf)?;

                    println!("Amount of opened windows currently: {}", self.windows.len());
                }
                _ => {}
            }

            self.conn.flush()?;
        }
    }
}
