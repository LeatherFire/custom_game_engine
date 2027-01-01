use super::*;

fn rear_drive(differential: Differential) -> VehicleSpec {
    let mut spec = VehicleSpec::default();
    spec.transmission.differential = differential;
    for wheel in &mut spec.wheels {
        wheel.driven = wheel.axle != 0;
    }
    spec
}

fn gas() -> Drive {
    Drive {
        throttle: 1.,
        ..Default::default()
    }
}

#[test]
fn damage_releases_half_shaft_and_preserves_differential_behavior() {
    use Differential::*;
    for mode in [Open, LimitedSlip, Locked] {
        let spec = rear_drive(mode);
        let t = &spec.transmission;
        let mut d = Powertrain::new(&spec);
        let mut wheels = [WheelState::default(); 4];
        d.detach(&spec, 2);
        let bound = t.clutch_torque * t.ratios[0] * t.final_drive * t.efficiency;
        // A stopped shaft and revving engine saturate the clutch.
        d.omega = 6500. / RPM;
        let output = d.step(&spec, gas(), 0., &wheels);
        let expected = match mode {
            Open => 0.,
            LimitedSlip => t.bias,
            Locked => 1.,
        };
        assert_eq!(output.torque[2], 0.);
        assert!((output.torque[3] - bound * expected).abs() < 1e-8);
        wheels[2].angular_speed = -170.;
        wheels[3].angular_speed = 30.;
        d.couple(&spec, &mut wheels);
        assert_eq!(wheels[2].angular_speed, -170.);
        assert_eq!(wheels[2].drive_torque, 0.);
        assert!((wheels[3].angular_speed - 30.).abs() < 1e-10);
        println!("{mode:?} · surviving wheel {:.2} Nm", output.torque[3]);
        d.detach(&spec, 3);
        let stopped = d.step(&spec, gas(), 0., &wheels);
        assert_eq!(stopped.torque, [0.; MAX_WHEELS]);
        assert!(d.rpm().is_finite());
        let reset = Powertrain::new(&spec);
        assert_eq!(reset.detached, 0);
        assert_eq!(&reset.shares[..4], &[0., 0., 0.5, 0.5]);
        assert_eq!(reset.capacity, 1.);
    }
}

#[test]
fn damage_shift_guard_reads_only_loaded_connected_shafts() {
    use Differential::*;
    for mode in [Open, LimitedSlip, Locked] {
        let spec = rear_drive(mode);
        let t = &spec.transmission;
        let mut d = Powertrain::new(&spec);
        d.detach(&spec, 2);
        let mut wheels = [WheelState::default(); 4];
        let omega = 7050. / RPM;
        let speed = omega / (t.final_drive * t.ratios[0]);
        let road = speed * spec.wheels[3].radius;
        wheels[3].angular_speed = speed;
        wheels[2].angular_speed = -500.;
        d.omega = omega;
        for _ in 0..24 {
            d.step(&spec, gas(), road, &wheels);
        }
        assert!(!d.shifting());
        wheels[3].contact = true;
        wheels[3].load = 3500.;
        for _ in 0..60 {
            d.step(&spec, gas(), road, &wheels);
        }
        println!("{mode:?} · {:.0} rpm, gear {}", d.rpm(), d.gear());
        if mode == Open {
            assert_eq!(d.gear(), 1);
            assert!(d.rpm() > spec.engine.max_rpm * 0.95);
        } else {
            assert_eq!(d.gear(), 2);
        }
    }
}

#[test]
fn damage_keeps_intact_axle_and_ignores_non_driven_wheel() {
    let mut spec = VehicleSpec::default();
    spec.transmission.differential = Differential::Open;
    let mut d = Powertrain::new(&spec);
    d.detach(&spec, 2);
    assert_eq!(&d.shares[..4], &[0.5, 0.5, 0., 0.]);
    assert_eq!(d.capacity, spec.transmission.front_split);
    d.detach(&spec, 3);
    assert_eq!(&d.shares[..4], &[0.5, 0.5, 0., 0.]);
    let spec = rear_drive(Differential::Open);
    let mut d = Powertrain::new(&spec);
    d.detach(&spec, 0);
    assert_eq!(&d.shares[..4], &[0., 0., 0.5, 0.5]);
    assert_eq!(d.capacity, 1.);
    assert_eq!(d.detached, 1);
}

#[test]
fn damage_weak_engine_and_slipping_gearbox_affect_the_same_clutch() {
    let spec = rear_drive(Differential::Locked);
    let wheels = [WheelState::default(); 4];
    let under_load = |power, loss| {
        let mut d = Powertrain::new(&spec);
        d.output = power;
        d.gearbox_loss = loss;
        let output = d.step(&spec, gas(), 0., &wheels);
        (output.torque.iter().sum::<f64>(), d.rpm())
    };
    let good = under_load(1., 0.);
    let weak = under_load(0.4, 0.);
    let slip = under_load(1., 0.92);
    let failed = under_load(1., 1.);
    assert!(0. < weak.0 && weak.0 < good.0);
    assert!(0. < slip.0 && slip.0 < good.0 && slip.1 > good.1);
    assert_eq!(failed.0, 0.);
    assert!(failed.1 > slip.1);
    println!("launch Nm/rpm · good {good:?}, weak {weak:?}, slip {slip:?}, failed {failed:?}");
}

#[test]
fn damage_delays_gear_engagement_without_extending_an_active_shift() {
    let spec = rear_drive(Differential::Locked);
    let wheels = [WheelState::default(); 4];
    let steps = |loss| {
        let mut d = Powertrain::new(&spec);
        d.gearbox_loss = loss;
        for tick in 0..120 {
            let command = Drive {
                gear: Some(2),
                ..gas()
            };
            let output = d.step(&spec, command, 0., &wheels);
            if d.gear() == 2 {
                return tick;
            }
            assert!(d.shifting());
            assert_eq!(output.torque, [0.; MAX_WHEELS]);
        }
        panic!("stuck shift");
    };
    println!(
        "gear delay ticks · healthy {} damaged {}",
        steps(0.),
        steps(0.75)
    );
    assert!(steps(0.75) > steps(0.) + 30);
}
