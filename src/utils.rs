macro_rules! assert_eq_len {
    ($first:expr, $($rest:expr),+ $(,)?) => {
        let expected = $first.len();
        $(
            assert_eq!(expected, $rest.len(), "Inputs must have the same length");
        )+
    };
}
pub(crate) use assert_eq_len;