use x11rb::connection::Connection;
use x11rb::protocol::{Event, xproto::*};
use x11rb::rust_connection::RustConnection;

use std::collections::HashMap;
use std::error::Error;

use crate::plugins::window_resizer::{self, resize};

// new will connect to the X server and create a new wm instance
// init will instruct the X server that we want to listen to some events
// run will be our infinite loop that listens for X server events

// perhaps everything should be turned into traits?
// so many window manager projects pre-define their projects functions
// i think event functions are made for configuration perhaps?
// im unsure

pub enum ConfAction {
    SwitchWorkspaces(usize)
}

pub struct Config {
    pub keybinds: HashMap<Keycode, ConfAction>,
    pub gap: i32,
    pub color: u32,
}

pub struct Mywm {
    conn: RustConnection,
    screen_num: usize,
    workspaces: Vec<Vec<Window>>,
    current: usize,
    conf: Config
}

impl Mywm {
    pub fn screen(&self) -> &Screen {
        &self.conn.setup().roots[self.screen_num]
    }

    pub fn switch_workspace(&mut self, n: usize) -> Result<(), Box<dyn std::error::Error>> {
        let switch_num = n as i32;

        if self.current == n {return Ok(());}

        if self.current as i32 == switch_num {
            return Ok(());
        }

        for w in &self.workspaces[self.current] {
            self.conn.unmap_window(*w)?;
        }

        self.current = switch_num as usize;

        for w in &self.workspaces[self.current] {
            self.conn.map_window(*w)?;
        }

        self.conn.flush()?;

        Ok(())
    }

    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (conn, screen_num) = x11rb::connect(None)?;

        let mut keybinds = HashMap::new();
        let switch_key = [10, 11, 12, 13, 14, 15, 16, 17, 18];

        for (i, n) in switch_key.iter().enumerate() {
            keybinds.insert(*n, ConfAction::SwitchWorkspaces(i));
        }

        Ok(Mywm {
            conn,
            screen_num,
            workspaces: vec![Vec::new(); 9],
            current: 0,
            conf: {
                Config {
                    keybinds: keybinds,
                    gap: 2,
                    color: 0xFFFFFF
                }
            }
        })
    }

    pub fn init(&self) -> Result<(), Box<dyn std::error::Error>> {
        let screen = self.screen();

        let change = &ChangeWindowAttributesAux::new().event_mask(
            EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT | EventMask::ENTER_WINDOW | EventMask::KEY_PRESS
        );

        self.conn.change_window_attributes(screen.root, change)?.check()?;

        for (key, _) in &self.conf.keybinds {
            for extra in [ModMask::from(0u16), ModMask::LOCK, ModMask::M2, ModMask::LOCK | ModMask::M2] {
                self.conn.grab_key(true, screen.root, ModMask::M1 | extra, *key, GrabMode::ASYNC, GrabMode::ASYNC)?;
            }
        }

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
                    if self.workspaces[self.current].contains(&e.window) {
                        resize(&self.workspaces[self.current], &self.screen(), &self.conn, &self.conf)?;
                    } else {
                        let aux = &ConfigureWindowAux::from_configure_request(&e);
                        self.conn.configure_window(e.window, aux)?;
                    }
                    println!("A window have requested and recieved its configuration");
                },
                Event::EnterNotify(e) => {
                    if e.event == self.screen().root {
                        self.conn.set_input_focus(InputFocus::NONE, e.event, x11rb::CURRENT_TIME)?;
                    } else {
                        self.conn.set_input_focus(InputFocus::POINTER_ROOT, e.event, x11rb::CURRENT_TIME)?;
                    }
                },
                Event::DestroyNotify(e) => {
                    for ws in self.workspaces.iter_mut() {
                        ws.retain(|&w| w != e.window);
                    }

                    resize(&self.workspaces[self.current], &self.screen(), &self.conn, &self.conf)?;
                    println!("A window have been destroyed - Amount of current windows: {}", self.workspaces[self.current].len());
                },
                Event::MapRequest(e) => {
                    self.conn.map_window(e.window)?;
                    self.conn.flush()?;
                    self.conn.set_input_focus(InputFocus::POINTER_ROOT, e.window, x11rb::CURRENT_TIME)?;

                    println!("A window have requested and recieved its map");

                    self.workspaces[self.current].push(e.window);
                    resize(&self.workspaces[self.current], &self.screen(), &self.conn, &self.conf)?;

                    println!("Amount of opened windows currently: {}", self.workspaces[self.current].len());
                },
                Event::KeyPress(e) => {
                    println!("key: {}", &e.detail);
                    if let Some(&ConfAction::SwitchWorkspaces(n)) = self.conf.keybinds.get(&e.detail) {
                        self.switch_workspace(n)?;
                        println!("Current: {}", self.current);
                    }
                }
                _ => {}
            }

            self.conn.flush()?;
        }
    }
}
