//! EntityMinecart rail projection and the shared boat/cart watcher poses.
use crate::{BlockState, World};
#[derive(Clone, Debug)]
pub struct VehiclePose {
    pub hit_ticks: i32,
    pub direction: i32,
    pub damage: f32,
    pub display: i32,
    pub offset: i32,
    pub custom: bool,
    pub powered: bool,
    pub rails: Rails,
}
impl Default for VehiclePose {
    fn default() -> Self {
        Self {
            hit_ticks: 0,
            direction: 1,
            damage: 0.0,
            display: 0,
            offset: 6,
            custom: false,
            powered: false,
            rails: Rails::default(),
        }
    }
}
impl VehiclePose {
    pub fn tick(&mut self) {
        self.hit_ticks = self.hit_ticks.saturating_sub(1).max(0);
        self.damage = (self.damage - 1.0).max(0.0);
    }
}
/// Model-time queries cover at most the interpolated rail and its 0.3-block
/// neighbours. Capture a bounded 3x3x3 neighbourhood during the world tick.
#[derive(Clone, Debug)]
pub struct Rails {
    origin: [i32; 3],
    cells: [BlockState; 27],
}
impl Default for Rails {
    fn default() -> Self {
        Self {
            origin: [0; 3],
            cells: [BlockState(u16::MAX); 27],
        }
    }
}
pub const RAILS: [[[i32; 3]; 2]; 10] = [
    [[0, 0, -1], [0, 0, 1]],
    [[-1, 0, 0], [1, 0, 0]],
    [[-1, -1, 0], [1, 0, 0]],
    [[-1, 0, 0], [1, -1, 0]],
    [[0, 0, -1], [0, -1, 1]],
    [[0, -1, -1], [0, 0, 1]],
    [[0, 0, 1], [1, 0, 0]],
    [[0, 0, 1], [-1, 0, 0]],
    [[0, 0, -1], [-1, 0, 0]],
    [[0, 0, -1], [1, 0, 0]],
];
impl Rails {
    pub fn snapshot(&mut self, world: &World, at: [f64; 3]) {
        self.origin = at.map(|v| v.floor() as i32 - 1);
        for x in 0..3 {
            for y in 0..3 {
                for z in 0..3 {
                    self.cells[(x * 3 + y) * 3 + z] = world
                        .block(
                            self.origin[0] + x as i32,
                            self.origin[1] + y as i32,
                            self.origin[2] + z as i32,
                        )
                        .unwrap_or(BlockState(u16::MAX));
                }
            }
        }
    }
    fn state(&self, at: [i32; 3]) -> Option<BlockState> {
        let d = std::array::from_fn::<_, 3, _>(|i| at[i] - self.origin[i]);
        if d.iter().any(|v| !(0..3).contains(v)) {
            return None;
        }
        Some(self.cells[((d[0] * 3 + d[1]) * 3 + d[2]) as usize])
    }
    fn shape(&self, at: [i32; 3]) -> Option<usize> {
        let state = self.state(at)?;
        let shape = match state.block_id() {
            66 => state.metadata(),
            27 | 28 | 157 => state.metadata() & 7,
            _ => return None,
        };
        (shape < 10).then_some(usize::from(shape))
    }
    fn block(&self, at: [f64; 3]) -> Option<([i32; 3], usize)> {
        let mut cell = at.map(|v| v.floor() as i32);
        let below = [cell[0], cell[1] - 1, cell[2]];
        if self.shape(below).is_some() {
            cell = below;
        }
        self.shape(cell).map(|shape| (cell, shape))
    }
    /// EntityMinecart.func_70489_a: 0.3-block normalized horizontal step,
    /// including transitions onto the higher rail of an ascending shape.
    pub fn offset(&self, at: [f64; 3], distance: f64) -> Option<[f64; 3]> {
        let (cell, shape) = self.block(at)?;
        let [a, b] = RAILS[shape];
        let dx = f64::from(b[0] - a[0]);
        let dz = f64::from(b[2] - a[2]);
        let len = (dx * dx + dz * dz).sqrt();
        let mut p = [
            at[0] + dx / len * distance,
            f64::from(cell[1]) + if (2..=5).contains(&shape) { 1.0 } else { 0.0 },
            at[2] + dz / len * distance,
        ];
        for end in [a, b] {
            if end[1] != 0
                && p[0].floor() as i32 - cell[0] == end[0]
                && p[2].floor() as i32 - cell[2] == end[2]
            {
                p[1] += f64::from(end[1]);
                break;
            }
        }
        self.project(p)
    }
    /// EntityMinecart.func_70495_a: projection onto the rail segment.
    pub fn project(&self, at: [f64; 3]) -> Option<[f64; 3]> {
        let (cell, shape) = self.block(at)?;
        let [a, b] = RAILS[shape];
        let a = std::array::from_fn::<_, 3, _>(|i| {
            f64::from(cell[i]) + if i == 1 { 0.0625 } else { 0.5 } + f64::from(a[i]) * 0.5
        });
        let b = std::array::from_fn::<_, 3, _>(|i| {
            f64::from(cell[i]) + if i == 1 { 0.0625 } else { 0.5 } + f64::from(b[i]) * 0.5
        });
        let d = [b[0] - a[0], (b[1] - a[1]) * 2.0, b[2] - a[2]];
        let t = if d[0] == 0.0 {
            at[2] - f64::from(cell[2])
        } else if d[2] == 0.0 {
            at[0] - f64::from(cell[0])
        } else {
            ((at[0] - a[0]) * d[0] + (at[2] - a[2]) * d[2]) * 2.0
        };
        Some([
            a[0] + d[0] * t,
            a[1] + d[1] * t
                + if d[1] < 0.0 {
                    1.0
                } else if d[1] > 0.0 {
                    0.5
                } else {
                    0.0
                },
            a[2] + d[2] * t,
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rail_projection_preserves_flat_axes_and_slope_height() {
        let mut rails = Rails {
            origin: [-1, 3, -1],
            ..Default::default()
        };
        for shape in 0..10 {
            rails.cells[13] = BlockState((66 << 4) | shape);
            let center = rails.project([0.5, 4.0, 0.5]).unwrap();
            assert_eq!(
                center[1],
                if (2..=5).contains(&shape) {
                    4.5625
                } else {
                    4.0625
                }
            );
            let before = rails.offset([0.5, 4.0, 0.5], -0.3).unwrap();
            let after = rails.offset([0.5, 4.0, 0.5], 0.3).unwrap();
            assert!((before[1] + after[1] - 2.0 * center[1]).abs() < 1e-12);
        }
        rails.cells[13] = BlockState(66 << 4);
        assert_eq!(rails.project([0.2, 4.0, 0.7]), Some([0.5, 4.0625, 0.7]));
        rails.cells[13] = BlockState((66 << 4) | 1);
        assert_eq!(rails.project([0.2, 4.0, 0.7]), Some([0.2, 4.0625, 0.5]));
        rails.cells[13] = BlockState((66 << 4) | 2);
        assert_eq!(rails.project([0.25, 4.0, 0.5]), Some([0.25, 4.3125, 0.5]));
        assert!(rails.project([10.0, 4.0, 10.0]).is_none());
    }
}
