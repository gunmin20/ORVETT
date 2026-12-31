use orvett::prelude::*;
use std::rc::Rc;

struct Setup;
impl Plugin for Setup {
    fn build(self, app: &mut App) {
        app.world_mut().insert_resource(String::from("P"));
        app.add_system(Stage::Startup, |w, _| {
            w.resource_mut::<String>().unwrap().push('S')
        });
    }
}

#[test]
fn ready_registration_chains_with_existing_methods_in_order()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::default();
    app.set_logger(|_| {})
        .try_add_plugin(Setup)?
        .try_add_system(Stage::FixedUpdate, |w, _| {
            w.resource_mut::<String>().unwrap().push('F')
        })?
        .try_add_fallible_system(Stage::Update, |w, _| {
            w.resource_mut::<String>().ok_or("missing trace")?.push('U');
            Ok::<_, &str>(())
        })?
        .add_system(Stage::Shutdown, |w, _| {
            w.resource_mut::<String>().unwrap().push('X')
        });
    assert_eq!(app.world().resource::<String>().unwrap(), "P");
    app.run_ticks(2)?;
    app.shutdown()?;
    assert_eq!(app.world().resource::<String>().unwrap(), "PSFUFUX");
    Ok(())
}

struct MustNotBuild;
impl Plugin for MustNotBuild {
    fn build(self, _: &mut App) {
        panic!("rejected plugin was invoked")
    }
}

fn check_rejection(app: &mut App, state: Lifecycle) {
    let before = app.world().stats();
    let time = (
        app.clock().frame(),
        app.clock().tick(),
        app.clock().diagnostics(),
    );
    assert_eq!(
        app.try_add_plugin(MustNotBuild).err(),
        Some(RegistrationError::Plugin { state })
    );
    // Even stages that will never execute must not retain a rejected closure.
    let probe = Rc::new(());
    for stage in [
        Stage::Startup,
        Stage::FixedUpdate,
        Stage::Update,
        Stage::Shutdown,
    ] {
        let expected = Some(RegistrationError::System { stage, state });
        let token = probe.clone();
        assert_eq!(
            app.try_add_system(stage, move |_, _| panic!("unexpected system {token:?}"))
                .err(),
            expected
        );
        let token = probe.clone();
        assert_eq!(
            app.try_add_fallible_system(stage, move |_, _| Err(format!(
                "unexpected system {token:?}"
            )))
            .err(),
            expected
        );
        assert_eq!(Rc::strong_count(&probe), 1);
    }
    assert_eq!(app.state(), state);
    assert_eq!(app.world().stats(), before);
    assert_eq!(
        (
            app.clock().frame(),
            app.clock().tick(),
            app.clock().diagnostics()
        ),
        time
    );
}

#[test]
fn rejected_requests_leave_active_and_stopped_apps_intact() -> Result<(), EngineError> {
    let mut app = App::default();
    app.set_logger(|_| {})
        .add_plugin(Setup)
        .add_system(Stage::Update, |w, _| {
            w.resource_mut::<String>().unwrap().push('U')
        })
        .add_system(Stage::Shutdown, |w, _| {
            w.resource_mut::<String>().unwrap().push('X')
        });
    app.run_ticks(1)?;
    check_rejection(&mut app, Lifecycle::Running);
    assert_eq!(app.world().resource::<String>().unwrap(), "PSU");
    app.run_ticks(1)?;
    app.shutdown()?;
    check_rejection(&mut app, Lifecycle::Stopped);
    assert_eq!(app.world().resource::<String>().unwrap(), "PSUUX");
    assert_eq!(app.start(), Err(EngineError::Stopped));
    Ok(())
}

#[test]
fn stopping_before_startup_closes_registration() {
    let mut app = App::default();
    app.set_logger(|_| {}).shutdown().unwrap();
    check_rejection(&mut app, Lifecycle::Stopped);
}

#[test]
fn runtime_error_is_reported_only_when_the_system_executes() {
    let mut app = App::default();
    app.set_logger(|_| {})
        .try_add_fallible_system(Stage::Update, |_, _| Err("missing input"))
        .unwrap();
    app.run_ticks(0).unwrap();
    check_rejection(&mut app, Lifecycle::Running);
    assert_eq!(
        app.run_ticks(1),
        Err(EngineError::Systems(vec![SystemFailure {
            stage: Stage::Update,
            index: 0,
            message: "missing input".into()
        }]))
    );
    check_rejection(&mut app, Lifecycle::Stopped);
}

#[test]
#[should_panic(expected = "plugins must be installed before startup")]
fn legacy_plugin_registration_still_panics() {
    let mut app = App::default();
    app.set_logger(|_| {}).start().unwrap();
    app.add_plugin(MustNotBuild);
}

#[test]
#[should_panic(expected = "register systems before startup")]
fn legacy_system_registration_still_panics() {
    let mut app = App::default();
    app.set_logger(|_| {}).start().unwrap();
    app.add_system(Stage::Update, |_, _| {});
}

#[test]
#[should_panic(expected = "register systems before startup")]
fn legacy_fallible_registration_still_panics() {
    let mut app = App::default();
    app.set_logger(|_| {}).shutdown().unwrap();
    app.add_fallible_system(Stage::Update, |_, _| Err("unexpected"));
}
