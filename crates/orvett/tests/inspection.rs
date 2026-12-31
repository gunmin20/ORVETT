use orvett::prelude::*;

#[test]
fn statistics_can_be_read_in_systems_and_after_cleanup() -> Result<(), EngineError> {
    let mut app = App::default();
    app.set_logger(|_| {})
        .add_system(Stage::Startup, |w, _| {
            let entity = w.spawn();
            w.insert(entity, true).unwrap();
            w.insert_resource(entity);
        })
        .add_system(Stage::FixedUpdate, |w, _| {
            let summary: WorldStats = w.stats();
            assert_eq!(
                summary,
                WorldStats {
                    entities: 1,
                    component_types: 1,
                    resources: 1
                }
            );
            let column: ComponentStats = w.component_stats().next().unwrap();
            assert_eq!(column.count, 1);
        })
        .add_system(Stage::Shutdown, |w, _| {
            let id = w.remove_resource::<Entity>().unwrap();
            assert!(w.despawn(id));
        });
    app.run_ticks(10)?;
    let before = app.world().stats();
    app.shutdown()?;
    assert_eq!(before.entities, 1);
    assert_eq!(
        app.world().stats(),
        WorldStats {
            component_types: 1,
            ..Default::default()
        }
    );
    assert_eq!(app.world().component_count::<bool>(), Some(0));
    Ok(())
}
