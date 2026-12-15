use x11rb::connection::Connection;
use x11rb::protocol::{Event, xproto::*};
use x11rb::rust_connection::RustConnection;

use std::error::Error;

// new will connect to the X server and create a new wm instance
// init will instruct the X server that we want to listen to some events
// run will be our infinite loop that listens for X server events

pub struct Mywm {
    conn: RustConnection,
    screen_num: usize,
}

impl Mywm {
    pub fn screen(&self) -> &Screen {
        &self.conn.setup().roots[self.screen_num]
    }

    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (conn, screen_num) = x11rb::connect(None)?;

        Ok(Mywm {
            conn,
            screen_num
        })
    }

    pub fn init(&self) -> Result<(), Box<dyn std::error::Error>> {
        let screen = self.screen();

        let change = &ChangeWindowAttributesAux::new().event_mask(
            EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT
        );

        self.conn.change_window_attributes(screen.root, change)?;

        self.conn.flush()?;

        println!("Subscribed to SUBSTRUCTURE_NOTIFY and SUBSTRUCTURE_REDIRECT successfully.");

        Ok(())
    }

    pub fn run(&self) -> Result<(), Box<dyn std::error::Error>>{
        println!("Listening for events.");

        loop {
            let event = self.conn.wait_for_event()?;

            match event {
                Event::MapRequest(e) => {
                    self.conn.map_window(e.window)?;
                    self.conn.flush()?;

                    println!("A window have requested and recieved its map");
                }
                _ => {}
            }

            self.conn.flush()?;
        }
    }
}
