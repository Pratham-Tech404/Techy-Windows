//! Commands shared between the app and its settings window.
use std::cell::RefCell;
use crate::events::{AppEvent, EventSender};
use crate::window::tray::TrayCommand;
thread_local! { static TO_APP: RefCell<Option<EventSender>> = const { RefCell::new(None) }; }
pub fn init(tx: &EventSender) { TO_APP.set(Some(tx.clone())); }
pub fn ask_restart() { TO_APP.with_borrow(|tx| { if let Some(tx) = tx { tx.send(AppEvent::Run(TrayCommand::Restart)); } }); }
