use std::error::Error;

use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::*;

mod mywm;

use mywm::{Mywm};

fn main() -> Result<(), Box<dyn Error>> {
    let wm = Mywm::new()?;

    wm.init()?;

    wm.run()?;

    Ok(())
}
