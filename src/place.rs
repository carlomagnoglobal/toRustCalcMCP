//! Where a value lives: a variable and the steps into it. Assignments resolve
//! to one, and calc's pointers are one.

use num_traits::{One, ToPrimitive};

use crate::number::Num;
use crate::value::Atom;

/// One step from a variable to an element or member inside it.
#[derive(Clone, Debug, PartialEq)]
pub enum Access {
    Index(Vec<Atom>),
    Flat(i64),
    /// `x.name`, with the number calc gives the name.
    Member(String, usize),
}

/// Which variable a name means.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Root {
    /// Whatever the name means where it is used.
    Current,
    Global,
    /// A local of the call at this depth.
    Frame(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub root: Root,
    pub name: String,
    pub path: Vec<Access>,
}

impl Place {
    /// The position of the last element step, which pointer arithmetic moves.
    pub fn position(&self) -> Option<i64> {
        match self.path.last()? {
            Access::Flat(i) => Some(*i),
            Access::Index(all) => match all.last()? {
                Atom::Num(n) if n.is_integer() => n.numer().to_i64(),
                _ => None,
            },
            Access::Member(..) => None,
        }
    }

    /// The place `by` elements further on.
    pub fn offset(&self, by: i64) -> Result<Place, String> {
        let error = || "pointer arithmetic needs a pointer to an element".to_string();
        let at = self.position().and_then(|at| at.checked_add(by));
        let at = at.ok_or_else(error)?;
        let mut moved = self.clone();
        match moved.path.last_mut() {
            Some(Access::Flat(i)) => *i = at,
            Some(Access::Index(all)) => {
                *all.last_mut().ok_or_else(error)? =
                    Atom::Num(Num::one() * Num::from_integer(at.into()));
            }
            _ => return Err(error()),
        }
        Ok(moved)
    }

    /// Whether two places are elements of the same structure.
    pub fn same_base(&self, other: &Place) -> bool {
        self.offset(0)
            .and_then(|a| Ok((a, other.offset(0)?)))
            .is_ok_and(|(a, b)| {
                let at = b.position().unwrap_or_default() - a.position().unwrap_or_default();
                a.offset(at).is_ok_and(|moved| moved == b)
            })
    }
}
