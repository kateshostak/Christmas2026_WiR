use day_12::*;

#[test]
fn test_present_count() {
    let mut workshop = Workshop::open();
    workshop.sleigh.load_sleigh(&workshop.children);
    assert_eq!(38, workshop.sleigh.total_presents());
}

#[test]
fn test_empty_sleigh() {
    let workshop = Workshop::open();
    assert_eq!(0, workshop.sleigh.total_presents());
}

#[test]
fn test_all_presents() {
    let workshop = Workshop::open();
    assert_eq!(51, all_presents(&workshop.children).len());
}

#[test]
fn test_weight() {
    let workshop = Workshop::open();
    assert_eq!(153, weight_presents(&all_presents(&workshop.children)));
}
