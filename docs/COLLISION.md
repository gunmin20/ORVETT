# Headless collision

The default prelude includes Collider, Shape, Contacts, Phase, ContactEvent, Movement, Vec2 and move_kinematic. Collider::new validates a finite center and positive finite half-extents or radius. Keep centers finite. Use world units. Collider.center is authoritative. Copy it to a visual transform after movement, accounting for the sprite pivot.

Set fixed for scenery and trigger for non-blocking sensors. Each side's mask must include the other's layer. In FixedUpdate, pass a displacement to move_kinematic. Other bodies remain stationary during this call. The engine resolves initial penetration, checks a swept point against expanded faces and circular arcs, then projects remaining travel onto the tangent. Eight passes bound work. Movement.exhausted signals discarded travel. Movement.triggers includes crossings even if the endpoint lies outside.

Keep one Contacts per world and call update once after all motion. Inclusive contact generates Enter, then Stay, then Exit on separation, filtering or deletion. Events describe endpoint pairs, skip fixed versus fixed and may refer to deleted handles. Contact geometry alone ignores masks. The query sweeps sorted minimum X bounds. Dense aligned scenes can still require quadratic work. Movement scans the collider column for each mover. There are no impulses, rotation or simultaneous moving-body sweeps.

Run `cargo run -p orvett --features render --example collision_playground`. Move the orange circle with WASD. Green sensors turn yellow, solid blue walls block and slide. Scroll to zoom or press Escape to exit.
