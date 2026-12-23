//! Entry point for `rune-calc`.

#![forbid(unsafe_code)]

fn main() {
    rune::run(rune_calc::app_spec());
}
