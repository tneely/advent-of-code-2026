mod calendar;
mod html;
mod http;
pub mod parse;
mod site;

pub use calendar::{Day, Part, YEAR};
pub use site::{Confirmation, Site};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
