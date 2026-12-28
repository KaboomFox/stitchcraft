//! Cases of the plan with the details sewn first that is kept (`REQ-AUTO-274`).

use super::saves;

#[test]
fn req_auto_274_a_plan_is_kept_that_saves_15_mm_and_a_tenth() {
    assert!(saves(15.0, 0.0) && !saves(15.0, 0.1), "15 mm at least");
    assert!(saves(100.0, 85.0) && !saves(100.0, 85.1));
    assert!(saves(1000.0, 900.0) && !saves(1000.0, 900.1), "and a tenth of a long one");
}
