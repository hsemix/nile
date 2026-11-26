//! Sorting a column of values the way `<nile-grid>` orders its rows, natively. A JavaScript comparator costs about
//! 0.6 µs a call and a 100,000-row sort makes some 1.7 million of them (a second); this does the same in a few
//! tens of milliseconds. The order is exactly `sortKey`/`keyCompare` in `ui/grid.js`: numbers (and dates and
//! booleans, which the script turns into numbers) first by value, then text by its lower-cased pieces around digit
//! runs ("item 2" before "item 10"), blanks last whichever way the column is sorted, ties keeping their order.

use std::cmp::Ordering;

/// A piece of a text key: the text between digit runs (always first, and between and after the numbers) or a
/// run of digits as a number.
enum Part {
    Text(String),
    Number(f64),
}

enum Key {
    Blank,
    Number(f64),
    Text(Vec<Part>),
}

/// `String(v).toLowerCase().split(/(\d+)/)` with the digit runs as numbers: text, number, text, number, ..., text.
fn natural_key(s: &str) -> Vec<Part> {
    let lower = s.to_lowercase();
    let mut parts = Vec::new();
    let mut rest = lower.as_str();
    loop {
        let at = rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len());
        parts.push(Part::Text(rest[..at].to_string()));
        rest = &rest[at..];
        if rest.is_empty() {
            return parts;
        }
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        parts.push(Part::Number(rest[..end].parse::<f64>().unwrap_or(f64::NAN)));
        rest = &rest[end..];
    }
}

fn numbers(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

/// `keyCompare`: numbers before text; text piece by piece (JavaScript compares strings by UTF-16 code unit).
fn compare(x: &Key, y: &Key) -> Ordering {
    match (x, y) {
        (Key::Number(a), Key::Number(b)) => numbers(*a, *b),
        (Key::Number(_), _) => Ordering::Less,
        (_, Key::Number(_)) => Ordering::Greater,
        (Key::Text(a), Key::Text(b)) => {
            for (p, q) in a.iter().zip(b) {
                match (p, q) {
                    (Part::Text(s), Part::Text(t)) if s != t => return s.encode_utf16().cmp(t.encode_utf16()),
                    (Part::Number(m), Part::Number(n)) if m != n => return numbers(*m, *n),
                    _ => {}
                }
            }
            a.len().cmp(&b.len())
        }
        _ => Ordering::Equal,
    }
}

/// The order (indexes into `values`) that sorts them. A value is `None` for blank, a number, or text.
pub fn sort_order(values: Vec<Option<Result<f64, String>>>, descending: bool) -> Vec<u32> {
    let keys: Vec<Key> = values
        .into_iter()
        .map(|v| match v {
            None => Key::Blank,
            Some(Ok(n)) => Key::Number(n),
            Some(Err(s)) => Key::Text(natural_key(&s)),
        })
        .collect();
    let mut order: Vec<u32> = (0..keys.len() as u32).collect();
    order.sort_by(|&a, &b| {
        let (x, y) = (&keys[a as usize], &keys[b as usize]);
        match (matches!(x, Key::Blank), matches!(y, Key::Blank)) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) if descending => compare(x, y).reverse(),
            (false, false) => compare(x, y),
        }
    });
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Option<Result<f64, String>> {
        Some(Err(s.to_string()))
    }

    #[test]
    fn text_sorts_by_its_digit_runs() {
        let v = vec![text("Item 10"), text("item 2"), text("Item 1"), text("apple"), text("item 2a")];
        assert_eq!(sort_order(v, false), vec![3, 2, 1, 4, 0]);
    }

    #[test]
    fn numbers_come_before_text_and_blanks_go_last_either_way() {
        let mk = || vec![text("b"), None, Some(Ok(3.0)), text("a"), Some(Ok(-1.0)), None];
        assert_eq!(sort_order(mk(), false), vec![4, 2, 3, 0, 1, 5]);
        assert_eq!(sort_order(mk(), true), vec![0, 3, 2, 4, 1, 5]);
    }

    #[test]
    fn ties_keep_their_order_and_pieces_decide() {
        let v = vec![text("x"), text("X"), text("x1"), text("x01"), text("x")];
        assert_eq!(sort_order(v, false), vec![0, 1, 4, 2, 3]);
        let d = vec![text("x"), text("X"), text("x1"), text("x01"), text("x")];
        assert_eq!(sort_order(d, true), vec![2, 3, 0, 1, 4]);
    }

    #[test]
    fn javascript_compares_strings_by_utf16_unit() {
        // U+FFFF is above U+1F600 as a code point but below its surrogate pair's first unit.
        let v = vec![text("\u{FFFF}"), text("\u{1F600}")];
        assert_eq!(sort_order(v, false), vec![1, 0]);
    }
}
