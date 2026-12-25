use day_12::*;

#[test]
fn test_present_count() {
    let mut workshop = Workshop::open();
    workshop
        .sleigh
        .load_sleigh(&workshop.children, &workshop.letters);
    assert_eq!(38, workshop.sleigh.total_presents());
}

#[test]
fn test_delivery_chimneys() {
    let mut workshop = Workshop::open();
    let (presents_ok, _) = workshop.manifest_sleigh();
    assert_eq!(
        presents_ok.iter().filter(|p| p.contains("chimney")).count(),
        14
    );
}

#[test]
fn test_delivery_doors() {
    let mut workshop = Workshop::open();
    let (presents_ok, _) = workshop.manifest_sleigh();
    assert_eq!(
        presents_ok.iter().filter(|p| p.contains("door")).count(),
        20
    );
}

#[test]
fn test_delivery_needs_checking() {
    let mut workshop = Workshop::open();
    let (_, needs_checking) = workshop.manifest_sleigh();
    assert_eq!(needs_checking.len(), 4);
}

#[test]
fn test_empty_sleigh() {
    let workshop = Workshop::open();
    assert_eq!(0, workshop.sleigh.total_presents());
}

#[test]
fn test_all_presents() {
    let workshop = Workshop::open();
    assert_eq!(
        51,
        all_presents(&workshop.children, &workshop.letters).len()
    );
}

#[test]
fn test_weight() {
    let workshop = Workshop::open();
    assert_eq!(
        153,
        weight_presents(&all_presents(&workshop.children, &workshop.letters))
    );
}

#[test]
fn test_choose() {
    let workshop = Workshop::open();
    assert_eq!(
        get_gift("Lyon".to_string(), "Élodie".to_string(), &workshop.children),
        Gift::Socks
    );

    assert_eq!(
        get_gift("Leeds".to_string(), "Sam".to_string(), &workshop.children),
        Gift::Book
    );
}

#[test]
fn test_check() {
    let workshop = Workshop::open();
    assert_eq!(
        get_behaviour("Leeds".to_string(), "Sam".to_string(), &workshop.children)
            .expect("No such kid found"),
        Behaviour::Naughty
    );
}
