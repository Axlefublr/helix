use ropey::RopeSlice;

pub fn slice_rfind(haystack: RopeSlice, needle: RopeSlice) -> Option<usize> {
    let (haystack_len, needle_len) = (haystack.len_chars(), needle.len_chars());
    if needle_len > haystack_len {
        return None;
    }
    (0..=(haystack_len - needle_len))
        .rev()
        .find(|&index| haystack.slice(index..(index + needle_len)) == needle)
}

/// ⇉ position *within* `haystack`
/// you may need to plus it with something if `haystack` is a subslice of what you're actually working with
pub fn slice_find(haystack: RopeSlice, needle: RopeSlice) -> Option<usize> {
    let (haystack_len, needle_len) = (haystack.len_chars(), needle.len_chars());
    if needle_len > haystack_len {
        return None;
    }
    (0..=(haystack_len - needle_len))
        .find(|&index| haystack.slice(index..(index + needle_len)) == needle)
}
