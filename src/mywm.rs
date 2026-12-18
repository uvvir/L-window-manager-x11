use x11rb::connection::Connection;
use x11rb::protocol::{Event, xproto::*};
use x11rb::rust_connection::RustConnection;

use std::collections::HashMap;
use std::env;
use std::hash::Hash;

use crate::plugins::helper;
use crate::plugins::window_resizer::{resize};

// new will connect to the X server and create a new wm instance
// init will instruct the X server that we want to listen to some events
// run will be our infinite loop that listens for X server events

// perhaps everything should be turned into traits?
// so many window manager projects pre-define their projects functions
// i think event functions are made for configuration perhaps?
// im unsure

#[derive(Clone)]
pub enum ConfAction {
    SwitchWorkspaces(usize),
    Execute(String)
}

pub struct Config {
    pub base_mod: ModMask,
    pub extra_mod: ModMask,
    pub keybinds: HashMap<(u16, Keycode), ConfAction>,
    pub gap: i32,
    pub color: u32,
    pub startup_commands: Vec<String>,
}

pub struct Mywm {
    display: String,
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

    // handled inside the WM
    pub fn switch_workspace(&mut self, n: usize) -> Result<(), Box<dyn std::error::Error>> {
        for w in &self.workspaces[self.current] {
            self.conn.unmap_window(*w)?;
        }

        self.current = n as usize;

        for w in &self.workspaces[self.current] {
            self.conn.map_window(*w)?;
        }

        resize(&self.workspaces[self.current], &self.screen(), &self.conn, &self.conf)?;

        self.conn.flush()?;

        Ok(())
    }

    pub fn startup(&self) {
        for c in &self.conf.startup_commands {
            match helper::execute(c, &self.display) {
                Ok(..) => {},
                Err(e) => {
                    println!("Couldn't run {} because of {}", c, e);
                }
            }
        }
    }

    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (conn, screen_num) = x11rb::connect(None)?;
        let display = env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
        let base_mod = ModMask::M1;
        let extra_mod = ModMask::CONTROL | base_mod;

        // Default configuration
        let mut keybinds: HashMap<(u16, Keycode), ConfAction> = HashMap::new();
        let switch_key = [10, 11, 12, 13, 14, 15, 16, 17, 18];

        for (i, n) in switch_key.iter().enumerate() {
            keybinds.insert((u16::from(base_mod), *n), ConfAction::SwitchWorkspaces(i));
        }

        keybinds.insert((u16::from(base_mod), 36 as u8), ConfAction::Execute(String::from("kitty")));

        Ok(Mywm {
            display,
            conn,
            screen_num,
            workspaces: vec![Vec::new(); 9],
            current: 0,
            conf: {
                Config {
                    base_mod: base_mod,
                    extra_mod: extra_mod,
                    keybinds: keybinds,
                    gap: 2,
                    color: 0xFFFFFF,
                    startup_commands: vec!["tint2".to_string(), "feh --bg-fill /home/vquery/Downloads/images/TranscodedWallpaper.png".to_string()]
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

        for ((m, key), _) in &self.conf.keybinds {
            for extra in [ModMask::from(0u16), ModMask::LOCK, ModMask::M2, ModMask::LOCK | ModMask::M2] {
                self.conn.grab_key(true, screen.root, ModMask::from(*m) | extra, *key, GrabMode::ASYNC, GrabMode::ASYNC)?;
            }
        }

        self.startup();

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

                    let allowed_mods = u16::from(ModMask::SHIFT | ModMask::CONTROL | ModMask::M1 | ModMask::M4);
                    let mods = u16::from(e.state) & allowed_mods;

                    let action = self.conf.keybinds.get(&(mods, e.detail)).cloned();

                    match action {
                        Some(ConfAction::SwitchWorkspaces(n)) => self.switch_workspace(n)?,
                        Some(ConfAction::Execute(c)) => {
                            if let Err(e) = helper::execute(&c, &self.display) {
                                println!("Can't run this {}: {}", c, e);
                            }
                        },
                        None => {}
                    }
                }
                _ => {}
            }

            self.conn.flush()?;
        }
    }
}
