use crate::emit;
pub(crate) mod string_ops;

use rand::{thread_rng, Rng};
use std::ops::Range;

pub struct Paginate<T> {
    list: Vec<T>,
    nth_window: usize,
    cursor_range: Range<usize>,
    cursor: usize,
    hovered: Option<T>,
}

impl<T> Paginate<T>
where
    T: Clone,
{
    pub fn new(list: Vec<T>) -> Self {
        let hovered = list.first().cloned();
        Self {
            list,
            nth_window: Default::default(),
            cursor_range: Default::default(),
            cursor: Default::default(),
            hovered,
        }
    }

    pub fn update_list(&mut self, list: Vec<T>) {
        *self = Self::new(list)
    }
}

impl<T> Paginate<T>
where
    T: Clone,
{
    pub fn next_elem(&mut self, wid_height: usize) -> bool {
        if self.list.is_empty() {
            emit!(Popup(vec!["List is empty".into()]));
            return true;
        }
        self.set_cursor_range(wid_height);
        let old_cursor = self.cursor;
        let old_window = self.nth_window;

        if self.cursor >= self.cursor_range.end {
            self.nth_window = self.nth_window.saturating_add(1).min(
                self.list
                    .windows(self.cursor_upper_bound(wid_height))
                    .count()
                    - 1,
            );
        } else {
            self.cursor = (self.cursor + 1).min(self.cursor_upper_bound(wid_height) - 1);
        }
        self.hovered = self.window(wid_height).get(self.cursor).cloned();
        self.cursor != old_cursor || self.nth_window != old_window
    }

    pub fn prev_elem(&mut self, wid_height: usize) -> bool {
        if self.list.is_empty() {
            emit!(Popup(vec!["List is empty".into()]));
            return true;
        }
        self.set_cursor_range(wid_height);
        let old_cursor = self.cursor;
        let old_window = self.nth_window;

        if self.cursor < self.cursor_range.start {
            self.nth_window = self.nth_window.saturating_sub(1);
        } else {
            self.cursor = self.cursor.saturating_sub(1);
        }

        self.hovered = self.window(wid_height).get(self.cursor).cloned();
        self.cursor != old_cursor || self.nth_window != old_window
    }

    pub fn first_elem(&mut self, wid_height: usize) -> bool {
        if self.list.is_empty() {
            emit!(Popup(vec!["List is empty".into()]));
            return true;
        }

        let mut changed = false;
        while self.prev_elem(wid_height) {
            changed = true;
        }
        changed
    }

    pub fn last_elem(&mut self, wid_height: usize) -> bool {
        if self.list.is_empty() {
            emit!(Popup(vec!["List is empty".into()]));
            return true;
        }

        let mut changed = false;
        while self.next_elem(wid_height) {
            changed = true;
        }
        changed
    }

    pub fn page_down(&mut self, wid_height: usize) -> bool {
        if self.list.is_empty() {
            emit!(Popup(vec!["List is empty".into()]));
            return true;
        }

        let mut changed = false;
        for _ in 0..wid_height.max(1) {
            if !self.next_elem(wid_height) {
                break;
            }
            changed = true;
        }
        changed
    }

    pub fn page_up(&mut self, wid_height: usize) -> bool {
        if self.list.is_empty() {
            emit!(Popup(vec!["List is empty".into()]));
            return true;
        }

        let mut changed = false;
        for _ in 0..wid_height.max(1) {
            if !self.prev_elem(wid_height) {
                break;
            }
            changed = true;
        }
        changed
    }

    pub fn rand_elem(&mut self, wid_height: usize) -> bool {
        if self.list.is_empty() {
            emit!(Popup(vec!["List is empty".into()]));
            return true;
        }
        self.set_cursor_range(wid_height);
        let old_cursor = self.cursor;
        let old_window = self.nth_window;

        self.cursor = thread_rng().gen_range(0..self.cursor_upper_bound(wid_height));

        let upper = self
            .list
            .windows(self.cursor_upper_bound(wid_height))
            .count()
            - 1;

        if upper > 0 {
            self.nth_window = thread_rng().gen_range(0..upper);
        }

        self.hovered = self.window(wid_height).get(self.cursor).cloned();
        self.cursor != old_cursor || self.nth_window != old_window
    }

    fn set_cursor_range(&mut self, wid_height: usize) {
        let mut b = self.cursor_upper_bound(wid_height);
        if self.cursor_upper_bound(wid_height) >= wid_height {
            b = self.cursor_upper_bound(wid_height).saturating_sub(3)
        }
        if self.nth_window == 0 {
            //first window
            self.cursor_range = 0..b;
        } else if self.nth_window
            == (self
                .list
                .windows(self.cursor_upper_bound(wid_height))
                .count()
                - 1)
        {
            // last_window
            self.cursor_range = 3..self.cursor_upper_bound(wid_height);
        } else {
            self.cursor_range = 3..self.cursor_upper_bound(wid_height) - 3;
        }
    }

    pub fn set_element_by_index(&mut self, index: usize, wid_height: usize) -> bool {
        if self.list.is_empty() {
            emit!(Popup(vec!["List is empty".into()]));
            return false;
        }

        if index >= self.list.len() {
            emit!(Popup(vec!["Index out of bounds".into()]));
            return false;
        }

        let old_cursor = self.cursor;
        let old_window = self.nth_window;

        self.nth_window = index / self.cursor_upper_bound(wid_height);
        self.cursor = index % self.cursor_upper_bound(wid_height);

        self.set_cursor_range(wid_height);
        self.hovered = self.window(wid_height).get(self.cursor).cloned();

        self.cursor != old_cursor || self.nth_window != old_window
    }

    fn cursor_upper_bound(&self, wid_height: usize) -> usize {
        wid_height.min(self.list.len())
    }

    pub fn window(&self, wid_height: usize) -> &[T] {
        self.list
            .windows(self.cursor_upper_bound(wid_height))
            .nth(self.nth_window)
            .unwrap_or(&[])
    }
    pub fn hovered(&self) -> Option<&T> {
        self.hovered.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::Paginate;

    #[test]
    fn jumps_to_first_and_last_elements() {
        let mut paginate = Paginate::new((0..30).collect::<Vec<_>>());

        assert!(paginate.last_elem(10));
        assert_eq!(paginate.hovered(), Some(&29));
        assert!(paginate.first_elem(10));
        assert_eq!(paginate.hovered(), Some(&0));
    }

    #[test]
    fn moves_by_a_page() {
        let mut paginate = Paginate::new((0..30).collect::<Vec<_>>());

        assert!(paginate.page_down(10));
        assert_ne!(paginate.hovered(), Some(&0));
        assert!(paginate.page_up(10));
        assert_eq!(paginate.hovered(), Some(&0));
    }
}
