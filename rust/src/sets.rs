//! Which designs somebody can get.
use crate::NEWEST_SET;

/// The set for somebody who joined at a certain time, for apps that do not save the number.
///
/// `upgrades` are the times when your app itself went over to set 2, set 3 and so on, in that
/// order. If it started with set 2, put the day it started first. Any type for times will do.
pub fn set_for<T: PartialOrd>(joined: &T, upgrades: &[T]) -> u32 {
    1 + upgrades.iter().filter(|&time| time <= joined).count() as u32
}

pub(crate) fn exists(set: u32) -> bool {
    (1..=NEWEST_SET).contains(&set)
}
