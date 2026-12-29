use std::fs;
use std::path::Path;
use std::str::FromStr;

const BOHR_TO_ANGSTROM: f32 = 0.529_177;

pub struct CubeAtom {
    pub number: u8,
    pub pos: [f32; 3],
}

pub struct CubeGrid {
    pub atoms: Vec<CubeAtom>,
    pub origin: [f32; 3],
    pub size: [usize; 3],
    pub step: [[f32; 3]; 3],
    pub values: Vec<f32>,
}

impl CubeGrid {
    pub fn value(&self, x: usize, y: usize, z: usize) -> f32 {
        let [_, ny, nz] = self.size;
        self.values[(x * ny + y) * nz + z]
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut words = text.lines().skip(2).flat_map(str::split_whitespace);

        let atom_count: i32 = read(&mut words)?;
        let mut origin = read_vec3(&mut words)?;

        let mut size = [0; 3];
        let mut step = [[0.0; 3]; 3];
        let mut unit = BOHR_TO_ANGSTROM;
        for axis in 0..3 {
            let n: i32 = read(&mut words)?;
            if n < 0 {
                unit = 1.0;
            }
            size[axis] = n.unsigned_abs() as usize;
            step[axis] = read_vec3(&mut words)?;
        }

        origin = origin.map(|v| v * unit);
        step = step.map(|s| s.map(|v| v * unit));

        let mut atoms = Vec::new();
        for _ in 0..atom_count.unsigned_abs() {
            let number: u8 = read(&mut words)?;
            let _charge: f32 = read(&mut words)?;
            let pos = read_vec3(&mut words)?.map(|v| v * unit);
            atoms.push(CubeAtom { number, pos });
        }

        if atom_count < 0 {
            let orbitals: usize = read(&mut words)?;
            if orbitals != 1 {
                return Err("only one orbital is supported in file".into());
            }
            let _id: i32 = read(&mut words)?;
        }

        let values = words
            .map(|w| w.parse::<f32>().map_err(|_| format!("wrong number: {w}")))
            .collect::<Result<Vec<_>, _>>()?;

        let expected = size[0]
            .checked_mul(size[1])
            .and_then(|n| n.checked_mul(size[2]))
            .ok_or("grid is too large")?;
        if values.len() != expected {
            return Err(format!("ecpected {expected} vales, got {}", values.len()));
        }

        Ok(Self { atoms, origin, size, step, values })
    }
}

fn read<'a, T: FromStr>(words: &mut impl Iterator<Item = &'a str>) -> Result<T, String> {
    let word = words.next().ok_or("file ended too early")?;
    word.parse().map_err(|_| format!("wrong number: {word}"))
}

fn read_vec3<'a>(words: &mut impl Iterator<Item = &'a str>) -> Result<[f32; 3], String> {
    Ok([read(words)?, read(words)?, read(words)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "test
test
1 0.0 0.0 0.
2 1.0 0.0 0.0
2 0.0 1.0 0.0
2 0.0 0.0 1.0
1 1.0 0.0 0.0 0.0
0 1 2 3 4 5
6 7
";

    #[test]
    fn parse_sample() {
        let grid = CubeGrid::parse(SAMPLE).unwrap();
        assert_eq!(grid.atoms.len(), 1);
        assert_eq!(grid.size, [2, 2, 2]);
        assert_eq!(grid.value(0, 0, 1), 1.0);
        assert_eq!(grid.value(1, 0, 0), 4.0);
    }

    #[test]
    fn rejects_truncated_file() {
        assert!(CubeGrid::parse(&SAMPLE.replace("6 7", "6")).is_err());
    }
} 