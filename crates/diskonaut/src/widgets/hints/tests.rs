use super::KeyHints;
use crate::config::{KeyBinding, Keybinds};

#[test]
fn hints_name_the_configured_keys() {
    let hints = KeyHints::new(&Keybinds {
        confirm: KeyBinding::char('Y'),
        ..Keybinds::default()
    });
    assert_eq!(hints.confirm, "Y");
    assert_eq!(hints.delete, "d");
    assert_eq!(hints.yes_no(), "(Y/n)");
}
