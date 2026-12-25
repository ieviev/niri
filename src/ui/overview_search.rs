#[derive(Debug, Default)]
pub struct OverviewSearch {
    query: String,
    selection: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
pub enum Nav {
    Prev,
    Next,
    First,
    Last,
    PagePrev,
    PageNext,
}

impl OverviewSearch {
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn is_active(&self) -> bool {
        !self.query.is_empty()
    }

    pub fn selection(&self) -> Option<usize> {
        self.selection
    }

    pub fn select(&mut self, index: usize) {
        self.selection = Some(index);
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn push(&mut self, c: char) {
        self.query.push(c);
        self.reset_selection();
    }

    pub fn pop(&mut self) {
        self.query.pop();
        self.reset_selection();
    }

    fn reset_selection(&mut self) {
        self.selection = self.is_active().then_some(0);
    }
}

pub fn navigate(nav: Nav, current: usize, len: usize, page: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let current = current.min(last);
    Some(match nav {
        Nav::Prev if current == 0 => last,
        Nav::Prev => current - 1,
        Nav::Next if current == last => 0,
        Nav::Next => current + 1,
        Nav::First => 0,
        Nav::Last => last,
        Nav::PagePrev => current.saturating_sub(page),
        Nav::PageNext => (current + page).min(last),
    })
}

fn position_matches(word: &str, monitor: usize, workspace: usize) -> bool {
    match word.split_once(':') {
        Some((mon, ws)) => {
            (mon.is_empty() || mon == monitor.to_string())
                && (ws.is_empty() || ws == workspace.to_string())
        }
        None => word == workspace.to_string(),
    }
}

pub fn matches(query: &str, monitor: usize, workspace: usize, title: &str, app_id: &str) -> bool {
    let title = title.to_lowercase();
    let app_id = app_id.to_lowercase();
    query.to_lowercase().split_whitespace().all(|word| {
        position_matches(word, monitor, workspace) || title.contains(word) || app_id.contains(word)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_match_title_or_app_id_in_any_order() {
        assert!(matches("foot host", 1, 1, "ian@host: ~", "foot"));
        assert!(!matches("term foot", 1, 1, "ian@host: ~", "foot"));
        assert!(matches("HOST", 1, 1, "ian@host: ~", "foot"));
        assert!(!matches("zzz", 1, 1, "ian@host: ~", "foot"));
    }

    #[test]
    fn workspace_number_word_matches_workspace() {
        assert!(matches("2 foot", 1, 2, "ian@host: ~", "foot"));
        assert!(!matches("2 foot", 1, 1, "ian@host: ~", "foot"));
        assert!(!matches("1 foot", 1, 12, "ian@host: ~", "foot"));
    }

    #[test]
    fn monitor_colon_workspace_word_matches_exactly() {
        assert!(matches("1:2 foot", 1, 2, "ian@host: ~", "foot"));
        assert!(!matches("1:2 foot", 2, 2, "ian@host: ~", "foot"));
        assert!(!matches("1:2 foot", 1, 1, "ian@host: ~", "foot"));
    }

    #[test]
    fn colon_alone_filters_by_monitor_or_workspace() {
        assert!(matches("1:", 1, 5, "ian@host: ~", "foot"));
        assert!(!matches("1:", 2, 5, "ian@host: ~", "foot"));
        assert!(matches(":2", 3, 2, "ian@host: ~", "foot"));
        assert!(!matches(":2", 3, 1, "ian@host: ~", "foot"));
    }

    #[test]
    fn colon_in_query_still_matches_title_text() {
        assert!(matches("host:", 1, 1, "ian@host: ~", "foot"));
    }

    #[test]
    fn navigation_wraps_and_clamps() {
        assert_eq!(navigate(Nav::Prev, 0, 3, 5), Some(2));
        assert_eq!(navigate(Nav::Next, 2, 3, 5), Some(0));
        assert_eq!(navigate(Nav::PagePrev, 1, 10, 4), Some(0));
        assert_eq!(navigate(Nav::PageNext, 5, 10, 4), Some(9));
        assert_eq!(navigate(Nav::Last, 0, 4, 4), Some(3));
        assert_eq!(navigate(Nav::First, 3, 4, 4), Some(0));
        assert_eq!(navigate(Nav::Next, 0, 0, 4), None);
    }

    #[test]
    fn typing_starts_selection_and_emptying_ends_it() {
        let mut s = OverviewSearch::default();
        assert_eq!(s.selection(), None);
        s.select(2);
        s.push('a');
        assert_eq!(s.selection(), Some(0));
        assert!(s.is_active());
        s.pop();
        assert_eq!(s.selection(), None);
        assert!(!s.is_active());
    }

    #[test]
    fn clear_drops_query_and_selection() {
        let mut s = OverviewSearch::default();
        s.push('a');
        s.select(3);
        s.clear();
        assert_eq!(s.query(), "");
        assert_eq!(s.selection(), None);
    }
}
