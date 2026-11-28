//! Translate GameActivity's UTF-16 text snapshots to winit's incremental IME events.
//! Keep committed text so Android deletion/autocorrection can replace earlier input.
#[derive(Default)]
pub(super) struct Buffer {
    committed: String,
}

#[derive(Debug, PartialEq)]
pub(super) struct Edit {
    pub delete: usize,
    pub commit: String,
    pub preedit: String,
    pub cursor: (usize, usize),
}

fn byte_offset(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        if units >= utf16 {
            return byte;
        }
        units += ch.len_utf16();
    }
    text.len()
}

impl Buffer {
    pub fn clear(&mut self) {
        self.committed.clear();
    }

    pub fn update(
        &mut self,
        text: &str,
        composition: Option<(usize, usize)>,
        selection: (usize, usize),
    ) -> Edit {
        let start = composition
            .filter(|(a, b)| a != b)
            .map(|(a, b)| byte_offset(text, a.min(b)))
            .unwrap_or(text.len());
        let committed = &text[..start];
        let common = self
            .committed
            .chars()
            .zip(committed.chars())
            .take_while(|(a, b)| a == b)
            .map(|(ch, _)| ch.len_utf8())
            .sum::<usize>();
        let delete = self.committed[common..].chars().count();
        let commit = committed[common..].to_owned();
        self.committed = committed.to_owned();
        let preedit = text[start..].to_owned();
        let a = byte_offset(text, selection.0)
            .saturating_sub(start)
            .min(preedit.len());
        let b = byte_offset(text, selection.1)
            .saturating_sub(start)
            .min(preedit.len());
        Edit {
            delete,
            commit,
            preedit,
            cursor: (a.min(b), a.max(b)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composition_commits_once_and_can_delete_committed_text() {
        let mut b = Buffer::default();
        assert_eq!(b.update("hel", Some((0, 3)), (3, 3)).preedit, "hel");
        assert_eq!(b.update("hello ", None, (6, 6)).commit, "hello ");
        assert_eq!(b.update("hello ", None, (6, 6)).commit, "");
        assert_eq!(b.update("hello", None, (5, 5)).delete, 1);
    }
    #[test]
    fn correction_replaces_only_changed_suffix() {
        let mut b = Buffer::default();
        b.update("teh", None, (3, 3));
        let edit = b.update("the ", None, (4, 4));
        assert_eq!(edit.delete, 2);
        assert_eq!(edit.commit, "he ");
    }
    #[test]
    fn unicode_composition_indices_are_utf16_not_bytes() {
        let mut b = Buffer::default();
        let edit = b.update("😀 日本", Some((3, 5)), (5, 5));
        assert_eq!(edit.commit, "😀 ");
        assert_eq!(edit.preedit, "日本");
        assert_eq!(edit.cursor, (6, 6));
        let committed = b.update("😀 日本", None, (5, 5));
        assert_eq!(committed.commit, "日本");
        let deleted = b.update("😀 日", None, (4, 4));
        assert_eq!(deleted.delete, 1);
    }
    #[test]
    fn changing_focus_resets_the_previous_input_buffer() {
        let mut b = Buffer::default();
        b.update("old", None, (3, 3));
        b.clear();
        let edit = b.update("new", None, (3, 3));
        assert_eq!(edit.delete, 0);
        assert_eq!(edit.commit, "new");
    }
}
