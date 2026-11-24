use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Debug, Clone, PartialEq)]
pub enum Bound<T: Copy>
// ...to fall in love...
{
    Fixed(T),
    Shared(Rc<Cell<T>>),
}

impl<T: Copy> Bound<T> {
    pub fn get(&self) -> T {
        match self {
            Bound::Fixed(value) => *value,
            Bound::Shared(cell) => cell.get(),
        }
    }

    pub fn set(&mut self, value: T) {
        match self {
            Bound::Fixed(fixed) => *fixed = value,
            Bound::Shared(cell) => cell.set(value),
        }
    }
}

impl Bound<f32> {
    pub(crate) fn unit(&self) -> f32 {
        unit(self.get())
    }

    pub(crate) fn set_unit(&mut self, value: f32) {
        self.set(unit(value));
    }
}

fn unit(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

impl<T: Copy> From<T> for Bound<T> {
    fn from(value: T) -> Self {
        Bound::Fixed(value)
    }
}

impl<T: Copy> From<Rc<Cell<T>>> for Bound<T> {
    fn from(cell: Rc<Cell<T>>) -> Self {
        Bound::Shared(cell)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundText(Text);

#[derive(Debug, Clone, PartialEq)]
enum Text {
    Fixed(String),
    Shared {
        source: Rc<RefCell<String>>,
        seen: String,
    },
}

impl BoundText {
    pub fn as_str(&self) -> &str {
        match &self.0 {
            Text::Fixed(text) => text,
            Text::Shared { seen, .. } => seen,
        }
    }

    pub(crate) fn refresh(&mut self) -> bool {
        let Text::Shared { source, seen } = &mut self.0 else {
            return false;
        };
        let current = source.borrow();
        if *current == *seen {
            return false;
        }
        seen.clone_from(&current);
        true
    }
}

impl From<String> for BoundText {
    fn from(text: String) -> Self {
        BoundText(Text::Fixed(text))
    }
}

impl From<&str> for BoundText {
    fn from(text: &str) -> Self {
        text.to_string().into()
    }
}

impl From<Rc<RefCell<String>>> for BoundText {
    fn from(source: Rc<RefCell<String>>) -> Self {
        let seen = source.borrow().clone();
        BoundText(Text::Shared { source, seen })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fixed_value_keeps_what_it_was_given_until_set() {
        let mut b: Bound<u32> = 3.into();
        assert_eq!(b.get(), 3);
        b.set(4);
        assert_eq!(b, Bound::Fixed(4));
    }

    #[test]
    fn a_shared_value_reads_and_writes_through_the_cell() {
        let cell = Rc::new(Cell::new(3));
        let mut b: Bound<u32> = cell.clone().into();
        cell.set(5);
        assert_eq!(b.get(), 5);
        b.set(6);
        assert_eq!(cell.get(), 6);
    }

    #[test]
    fn unit_values_are_clamped_to_zero_to_one_both_ways() {
        let cell = Rc::new(Cell::new(2.0));
        let mut b: Bound<f32> = cell.clone().into();
        assert_eq!(b.unit(), 1.0);
        cell.set(-1.0);
        assert_eq!(b.unit(), 0.0);
        cell.set(0.25);
        assert_eq!(b.unit(), 0.25);
        b.set_unit(7.0);
        assert_eq!(cell.get(), 1.0);
        b.set_unit(-7.0);
        assert_eq!(cell.get(), 0.0);
        b.set_unit(0.5);
        assert_eq!(cell.get(), 0.5);
    }

    #[test]
    fn fixed_text_never_changes() {
        let mut t: BoundText = "hi".into();
        assert!(!t.refresh());
        assert_eq!(t.as_str(), "hi");
        assert_eq!(BoundText::from("hi".to_string()), t);
    }

    #[test]
    fn shared_text_shows_the_source_and_says_when_it_changed() {
        let source = Rc::new(RefCell::new("one".to_string()));
        let mut t: BoundText = source.clone().into();
        assert_eq!(t.as_str(), "one");
        assert!(!t.refresh());
        *source.borrow_mut() = "two".into();
        assert_eq!(t.as_str(), "one");
        assert!(t.refresh());
        assert_eq!(t.as_str(), "two");
        assert!(!t.refresh());
    }
}
