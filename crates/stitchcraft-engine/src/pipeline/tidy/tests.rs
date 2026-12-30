//! Cases of the plan with the details sewn first that is kept (`REQ-AUTO-274`).

use super::{better, calm, hopeful, saves, stay};

#[test]
fn req_auto_274_a_plan_is_kept_that_saves_15_mm_and_a_tenth() {
    assert!(saves(15.0, 0.0) && !saves(15.0, 0.1), "15 mm at least");
    assert!(saves(100.0, 85.0) && !saves(100.0, 85.1));
    assert!(saves(1000.0, 900.0) && !saves(1000.0, 900.1), "and a tenth of a long one");
}

#[test]
fn req_auto_274_a_second_plan_goes_on_that_would_save_enough_with_a_fifth_less() {
    assert!(hopeful(55.0, 50.0) && !hopeful(54.9, 50.0), "40 mm left, 15 less");
    assert!(hopeful(1000.0, 1125.0) && !hopeful(1000.0, 1125.1), "900 mm left, a tenth less");
}

#[test]
fn req_auto_274_a_plan_is_kept_that_changes_thread_no_more_often_or_up_to_9_times() {
    assert!(calm(3, 9) && !calm(3, 10));
    assert!(calm(12, 12) && !calm(12, 13));
    // Less loose thread and few changes, both.
    assert!(better((100.0, 50.0), (3, 9)) && !better((100.0, 50.0), (3, 10)) && !better((100.0, 99.0), (3, 9)));
}

#[test]
fn req_auto_274_a_plan_is_kept_where_each_thread_keeps_two_thirds_of_its_place() {
    assert!(stay(1.0) && stay(2.0 / 3.0) && !stay(0.66));
}
