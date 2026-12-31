use macroquad::prelude::Vec3;

pub const ANGSTROM_TO_SCENE: f32 = 1.0;

pub fn domain_directions(domains: usize) -> Option<Vec<Vec3>> {
    let dirs = match domains {
        2 => vec![Vec3::X, -Vec3::X],
        3 => planar_ring(3),
        4 => [
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(1.0, -1.0, -1.0),
            Vec3::new(-1.0, 1.0, -1.0),
            Vec3::new(-1.0, -1.0, 1.0),
        ]
        .iter()
        .map(|v| v.normalize())
        .collect(),
        5 => {
            let mut v = planar_ring(3);
            v.push(Vec3::Z);
            v.push(-Vec3::Z);
            v
        }
        6 => vec![
            Vec3::X, -Vec3::X,
            Vec3::Y, -Vec3::Y,
            Vec3::Z, -Vec3::Z
        ],
        _ => return None,
    };
    Some(dirs)
}

fn planar_ring(n: usize) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            Vec3::new(a.cos(), a.sin(), 0.0)
        })
        .collect()
}

pub fn lone_pairs(valence: u8, bond_order_sum: u8) -> u8 {
    valence.saturating_sub(bond_order_sum) / 2
}

pub fn electron_domains(neighbors: usize, valence: u8, bond_order_sum: u8) -> usize {
    neighbors + lone_pairs(valence, bond_order_sum) as usize
}

//if zou find this, im sorry for for your eyes trying to uderstand this whatever, avg coding experience iin anything else than pyhtn ngl

pub fn place_neighbors(
    center: Vec3,
    bond_lengths: &[f32],
    domains: usize,
    lone_pairs: u8
) -> Option<Vec<Vec3>> {
    let mut dirs = domain_directions(domains)?;
    let n = bond_lengths.len();

    if n > dirs.len() {
        return None;
    }
    dirs.truncate(n);

    if n + lone_pairs as usize == domains {
        if let Some(angle) = target_angle(domains, lone_pairs) {
            tilt_towards_axis(&mut dirs, angle);
        }
    }

    Some(
        bond_lengths
            .iter()
            .zip(dirs.iter())
            .map(|(len, dir)| center + *dir * (*len * ANGSTROM_TO_SCENE))
            .collect()
    )
}

fn target_angle(domains: usize, lone_pairs:u8) -> Option<f32> {
    match (domains, lone_pairs) {
        (4, 1) => Some(107.0),
        (4, 2) => Some(104.5),
        _ => None,
    }
}

fn tilt_towards_axis(dirs: &mut [Vec3], angle_deg: f32) {
    let n = dirs.len();
    if n < 2 {
        return;
    }
    let s = dirs.iter().copied().sum::<Vec3>().normalize();
    let k = (std::f32::consts::TAU / n as f32).cos();
    let cos_t = angle_deg.to_radians().cos();
    let c = ((cos_t -k) / (1.0 - k)).sqrt();
    let sin = (1.0 - c * c).sqrt();

    for d in dirs.iter_mut() {
        let p = (*d - s * d.dot(s)).normalize();
        *d = s * c + p * sin;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn angle_deg(a: Vec3, b: Vec3) -> f32 {
        a.dot(b).acos().to_degrees()
    }

    #[test]
    fn linear_is_180() {
        let d = domain_directions(2).unwrap();
        assert!((angle_deg(d[0], d[1]) - 180.0).abs() < 0.01);
    }

    #[test]
    fn trigonal_is_120_and_balanced() {
        let d = domain_directions(3).unwrap();
        assert!((angle_deg(d[0], d[1]) - 120.0).abs() < 0.01);
        assert!(d.iter().copied().sum::<Vec3>().length() < 1e-5);
    }

    #[test]
    fn tetrahedron_is_109_47() {
        let d = domain_directions(4).unwrap();
        assert!((angle_deg(d[0], d[1]) - 109.47).abs() < 0.01); 
    }

    #[test]
    fn lone_pairs_known_molecules() {
        assert_eq!(lone_pairs(6, 2), 2); //H2O
        assert_eq!(lone_pairs(5, 3), 1); //NH3
        assert_eq!(lone_pairs(4, 4), 0); //CO2
        assert_eq!(lone_pairs(6, 6), 0); //SF6
    }

    #[test]
    fn water_angle_is_104_5() {
        let pos = place_neighbors(Vec3::ZERO, &[0.97, 0.97], 4, 2).unwrap();
        let a = angle_deg(pos[0].normalize(), pos[1].normalize());
        assert!((a - 104.5).abs() < 0.01);
    }
    #[test]
    fn ammonia_angle_is_107() {
        let pos = place_neighbors(Vec3::ZERO, &[1.0, 1.0, 1.0], 4, 1).unwrap();
        let a = angle_deg(pos[0].normalize(), pos[1].normalize());
        assert!((a - 107.0).abs() < 0.01);
    }

    //wh is rust debug build so slow imma kms
}