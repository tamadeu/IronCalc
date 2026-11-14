#![allow(clippy::unwrap_used)]

use crate::test::user_model::util::new_empty_user_model;

#[test]
fn groups_changes_into_one_undo_step() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "before").unwrap();

    let depth = model.undo_depth();
    model.set_user_input(0, 1, 1, "1").unwrap();
    model.set_user_input(0, 2, 1, "2").unwrap();
    model.set_user_input(0, 3, 1, "=A1+A2").unwrap();
    assert_eq!(model.undo_depth(), depth + 3);
    model.group_undo_since(depth);
    assert_eq!(model.undo_depth(), depth + 1);

    // A single undo reverts the three changes, in reverse order
    model.undo().unwrap();
    assert_eq!(
        model.get_formatted_cell_value(0, 1, 1),
        Ok("before".to_string())
    );
    assert_eq!(model.get_formatted_cell_value(0, 2, 1), Ok("".to_string()));
    assert_eq!(model.get_formatted_cell_value(0, 3, 1), Ok("".to_string()));

    // And a single redo applies them again
    model.redo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 3, 1), Ok("3".to_string()));
    assert!(!model.can_redo());
}

#[test]
fn grouping_zero_or_one_change_is_a_noop() {
    let mut model = new_empty_user_model();
    let depth = model.undo_depth();
    model.group_undo_since(depth);
    assert_eq!(model.undo_depth(), depth);

    model.set_user_input(0, 1, 1, "1").unwrap();
    model.group_undo_since(depth);
    assert_eq!(model.undo_depth(), depth + 1);
    model.undo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 1), Ok("".to_string()));
}
