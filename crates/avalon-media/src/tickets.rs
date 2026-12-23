//! A cinema ticket for every film the user saw to its end. They are the
//! user's: a film whose file is gone keeps its own.

use std::path::{Path, PathBuf};

use avalon_core::Image;
use serde::{Deserialize, Serialize};

use crate::kept;

/// The same film to its end twice in less than this was seen once.
const SAME_EVENING_S: u64 = 60 * 60;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ticket {
    /// Which one it is: the first is 1, and none is ever given again.
    pub number: u32,
    pub film: PathBuf,
    pub title: String,
    pub year: Option<u32>,
    pub poster: Vec<Image>,
    /// When it was over, in seconds since 1970.
    pub at: u64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// How many were ever given.
    given: u32,
    tickets: Vec<Ticket>,
}

pub struct Tickets {
    file: PathBuf,
    kept: Kept,
}

impl Tickets {
    pub fn open(file: PathBuf) -> Self {
        Self {
            kept: kept::read(&file).unwrap_or_default(),
            file,
        }
    }

    /// The last one first.
    pub fn all(&self) -> Vec<Ticket> {
        self.kept.tickets.iter().rev().cloned().collect()
    }

    /// One more, its number put on it.
    pub fn give(&mut self, mut ticket: Ticket) {
        let again = |film: &Path| {
            let last = self.kept.tickets.iter().rfind(|one| one.film == film);
            last.is_some_and(|last| ticket.at.saturating_sub(last.at) < SAME_EVENING_S)
        };
        if again(&ticket.film) {
            return;
        }
        self.kept.given += 1;
        ticket.number = self.kept.given;
        self.kept.tickets.push(ticket);
        self.save();
    }

    pub fn throw_away(&mut self, number: u32) {
        self.kept.tickets.retain(|one| one.number != number);
        self.save();
    }

    /// A failed write only costs a ticket.
    fn save(&self) {
        let _ = kept::write(&self.file, &self.kept);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_film_leaves_a_ticket() {
        let file = std::env::temp_dir().join(format!("avalon-tickets-{}.json", std::process::id()));
        let ticket = |film: &str, at| Ticket {
            number: 0,
            film: film.into(),
            title: film.to_owned(),
            year: None,
            poster: Vec::new(),
            at,
        };
        let mut tickets = Tickets::open(file.clone());
        tickets.give(ticket("a", 10_000));
        tickets.give(ticket("a", 10_060));
        tickets.give(ticket("b", 20_000));
        tickets.throw_away(2);
        tickets.give(ticket("a", 90_000));
        let numbers = |tickets: &Tickets| -> Vec<u32> {
            tickets.all().iter().map(|ticket| ticket.number).collect()
        };
        assert_eq!(numbers(&tickets), [3, 1]);
        assert_eq!(numbers(&Tickets::open(file.clone())), [3, 1]);
        std::fs::remove_file(file).unwrap();
    }
}
