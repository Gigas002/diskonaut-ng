use ::std::iter::FromIterator;
use ::unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

fn truncate_iter_to_unicode_width<Input, Collect>(iter: Input, width: usize) -> Collect
where
    Input: Iterator<Item = char>,
    Collect: FromIterator<char>,
{
    let mut chunk_width = 0;
    iter.take_while(|ch| {
        chunk_width += ch.width().unwrap_or(0);
        chunk_width <= width
    })
    .collect()
}

/// `row` cut to `max_length` columns by dropping its middle (`long[...]name`); rows of fewer
/// than 6 columns are cut at the end.
pub fn truncate_middle(row: &str, max_length: u16) -> String {
    if max_length < 6 {
        truncate_iter_to_unicode_width(row.chars(), max_length as usize)
    } else if row.width() > max_length as usize {
        let split_point = (max_length as usize / 2) - 2;
        let first_slice = truncate_iter_to_unicode_width::<_, String>(row.chars(), split_point);
        let second_slice =
            truncate_iter_to_unicode_width::<_, Vec<_>>(row.chars().rev(), split_point)
                .into_iter()
                .rev()
                .collect::<String>();

        if max_length.is_multiple_of(2) {
            format!("{}[...]{}", first_slice, second_slice)
        } else {
            format!("{}[..]{}", first_slice, second_slice)
        }
    } else {
        row.to_string()
    }
}

/// `row` cut to `max_len` columns, ending in `...` when something was cut.
pub fn truncate_end(row: &str, max_len: u16) -> String {
    let max_len = max_len as usize;
    if row.width() <= max_len {
        row.to_string()
    } else if max_len < 3 {
        truncate_iter_to_unicode_width(row.chars(), max_len)
    } else {
        let kept: String = truncate_iter_to_unicode_width(row.chars(), max_len - 3);
        format!("{kept}...")
    }
}
