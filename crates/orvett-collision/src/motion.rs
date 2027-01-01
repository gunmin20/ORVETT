use super::*;

/// First inward crossing of a rounded box. Intersect flat faces and the four
/// circular corner arcs separately so glancing hits slide along the true normal.
fn sweep(a: Collider, b: Collider, v: Vec2) -> Option<(f32, Vec2)> {
    let (h, r) = a.sum(b);
    let p = a.center - b.center;
    if (p.abs() - v.abs() - h).max_element() > r {
        return None;
    }
    let mut hit = None;
    let mut record = |t: f32, n: Vec2| {
        if (0.0..=1.).contains(&t) && v.dot(n) < 0. && hit.is_none_or(|(old, _)| t < old) {
            hit = Some((t, n));
        }
    };
    for i in 0..2 {
        if v[i] == 0. {
            continue;
        }
        let mut n = Vec2::ZERO;
        n[i] = -v[i].signum();
        let t = (n[i] * (h[i] + r) - p[i]) / v[i];
        let j = 1 - i;
        // A grazing box face at a tile seam has no inward crossing.
        let side = p[j] + t * v[j];
        if side.abs() < h[j] || (side.abs() == h[j] && (r > 0. || side * v[j] < 0.)) {
            record(t, n)
        }
    }
    if r > 0. {
        for sign in [
            Vec2::ONE,
            -Vec2::ONE,
            Vec2::new(1., -1.),
            Vec2::new(-1., 1.),
        ] {
            let offset = (p - h * sign).as_dvec2();
            let velocity = v.as_dvec2();
            let k = offset.dot(velocity);
            let l = velocity.length_squared();
            let disc = k * k - l * (offset.length_squared() - f64::from(r).powi(2));
            if disc < 0. {
                continue;
            }
            let t = (-k - disc.sqrt()) / l;
            let normal = (offset + velocity * t).normalize_or_zero().as_vec2();
            if (normal * sign).min_element() >= 0. {
                record(t as f32, normal)
            }
        }
    }
    hit
}

#[derive(Debug, Default)]
pub struct Movement {
    pub blocked: bool,
    /// Sensors touched along the actual path, including brief crossings.
    pub triggers: Vec<Entity>,
    pub exhausted: bool,
}

/// Move a single dynamic body against the other bodies' current positions.
/// Remaining motion is discarded if eight resolution passes are exhausted.
pub fn move_kinematic(world: &mut World, entity: Entity, mut delta: Vec2) -> Option<Movement> {
    let mut a = *world.get::<Collider>(entity)?;
    if a.fixed || !delta.is_finite() || !(a.center + delta).is_finite() {
        return None;
    }
    let mut result = Movement {
        exhausted: true,
        ..Default::default()
    };
    for _ in 0..8 {
        let others = || {
            world
                .query::<Collider>()
                .filter(|(e, b)| *e != entity && a.interacts(**b))
        };
        let mut penetration = 0.;
        let mut correction = Vec2::ZERO;
        let mut time = 1.;
        let mut normal = Vec2::ZERO;
        for (_, b) in others().filter(|(_, b)| !b.trigger && !a.trigger) {
            if let Some((n, d)) = a.contact(*b) {
                if d > penetration && a.center + n * d != a.center {
                    penetration = d;
                    correction = n * d;
                } else if d > 0. && n.dot(delta) < 0. {
                    // A sub-ULP correction cannot advance the center, but must still block inward travel.
                    normal = n;
                    time = 0.;
                }
            }
            if delta != Vec2::ZERO
                && let Some((t, n)) = sweep(a, *b, delta)
                && t <= time
            {
                time = t;
                normal = n;
            }
        }
        if penetration > 0. {
            a.center += correction;
            result.blocked = true;
            continue;
        }
        let travel = delta * time;
        for (e, b) in others().filter(|(_, b)| b.trigger || a.trigger) {
            if (a.contact(*b).is_some() || (travel != Vec2::ZERO && sweep(a, *b, travel).is_some()))
                && !result.triggers.contains(&e)
            {
                result.triggers.push(e);
            }
        }
        a.center += travel;
        if normal == Vec2::ZERO {
            result.exhausted = false;
            break;
        }
        result.blocked = true;
        delta = (delta - normal * delta.dot(normal)) * (1. - time);
        if delta.length_squared() < 1e-10 {
            result.exhausted = false;
            break;
        }
    }
    world.get_mut::<Collider>(entity)?.center = a.center;
    Some(result)
}
