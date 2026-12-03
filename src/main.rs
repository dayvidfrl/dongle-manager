use std::{cell::RefCell, rc::Rc};

use dongle_manager::{PROFILES, Session};

slint::slint! { export { Manager } from "ui/manager.slint"; }

fn bind_action(
    window: &Manager,
    session: &Rc<RefCell<Session>>,
    action: impl Fn(&mut Session, i32) + 'static,
) -> impl Fn(i32) + 'static {
    let window = window.as_weak();
    let session = Rc::clone(session);
    move |value| {
        if let Some(window) = window.upgrade() {
            let mut session = session.borrow_mut();
            action(&mut session, value);
            window.set_profile_index(session.selected() as i32);
            window.set_connected(session.connected());
            window.set_activity(session.activity().into());
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let window = Manager::new()?;
    let session = Rc::new(RefCell::new(Session::default()));
    window.set_profiles(slint::ModelRc::new(slint::VecModel::from(
        PROFILES.map(slint::SharedString::from).to_vec(),
    )));
    window.set_activity(session.borrow().activity().into());

    window.on_choose(bind_action(&window, &session, |session, index| {
        if let Ok(index) = usize::try_from(index) {
            session.select(index);
        }
    }));
    let toggle = bind_action(&window, &session, |session, _| session.toggle_connection());
    window.on_toggle(move || toggle(0));
    let check_driver = bind_action(&window, &session, |session, _| session.check_driver());
    window.on_check_driver(move || check_driver(0));

    window.run()
}
