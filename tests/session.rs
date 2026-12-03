use dongle_manager::Session;

#[test]
fn profile_changes_only_while_disconnected() {
    let mut session = Session::default();
    assert!(session.select(1));
    session.toggle_connection();
    assert!(session.connected());
    assert!(!session.select(0));
    assert_eq!(session.selected(), 1);
    session.toggle_connection();
    assert!(!session.connected());
    assert!(session.select(0));
}

#[test]
fn invalid_profile_is_rejected_and_actions_are_logged() {
    let mut session = Session::default();
    assert!(!session.select(usize::MAX));
    assert_eq!(session.selected(), 0);
    session.check_driver();
    session.toggle_connection();
    session.toggle_connection();
    assert!(session.activity().contains("No driver required"));
    assert!(session.activity().contains("Connected"));
    assert!(session.activity().contains("Disconnected"));
}
