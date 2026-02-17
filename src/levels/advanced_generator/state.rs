
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridPos {
    pub x: i32,
    pub y: i32,
}

impl GridPos {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn add(self, dx: i32, dy: i32) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }

    pub fn sub(self, dx: i32, dy: i32) -> Self {
        Self::new(self.x - dx, self.y - dy)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoxType {
    Normal,
    Mirror,
    Split,
    Entrance { inner_world: u32, inner_level: u32 },
    Recall,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BoxInstance {
    pub pos: GridPos,
    pub box_type: BoxType,
}

impl BoxInstance {
    pub fn new(pos: GridPos, box_type: BoxType) -> Self {
        Self { pos, box_type }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SolverState {
    pub level_depth: u8,
    pub player_pos: GridPos,
    pub boxes: Vec<BoxInstance>,
    pub recall_snapshot: Option<GridPos>,
    pub mirror_axis_x: Option<i32>,
    pub mirror_axis_y: Option<i32>,
    pub map_width: i32,
    pub map_height: i32,
    pub has_horizontal_loop: bool,
    pub has_vertical_loop: bool,
    pub walls: HashSet<GridPos>,
    pub targets: HashSet<GridPos>,
}

impl SolverState {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            level_depth: 0,
            player_pos: GridPos::new(1, 1),
            boxes: Vec::new(),
            recall_snapshot: None,
            mirror_axis_x: None,
            mirror_axis_y: None,
            map_width: width,
            map_height: height,
            has_horizontal_loop: false,
            has_vertical_loop: false,
            walls: HashSet::new(),
            targets: HashSet::new(),
        }
    }

    pub fn normalize_pos(&self, pos: GridPos) -> GridPos {
        let mut x = pos.x;
        let mut y = pos.y;

        if self.has_horizontal_loop {
            x = x.rem_euclid(self.map_width);
        }
        if self.has_vertical_loop {
            y = y.rem_euclid(self.map_height);
        }

        GridPos::new(x, y)
    }

    pub fn is_wall(&self, pos: GridPos) -> bool {
        let pos = self.normalize_pos(pos);
        self.walls.contains(&pos)
    }

    pub fn is_in_bounds(&self, pos: GridPos) -> bool {
        if self.has_horizontal_loop && self.has_vertical_loop {
            return true;
        }

        let x_ok = if self.has_horizontal_loop {
            true
        } else {
            pos.x >= 0 && pos.x < self.map_width
        };

        let y_ok = if self.has_vertical_loop {
            true
        } else {
            pos.y >= 0 && pos.y < self.map_height
        };

        x_ok && y_ok
    }

    pub fn get_box_at(&self, pos: GridPos) -> Option<&BoxInstance> {
        let pos = self.normalize_pos(pos);
        self.boxes.iter().find(|b| self.normalize_pos(b.pos) == pos)
    }

    pub fn get_mirror_pos(&self, pos: GridPos) -> Option<GridPos> {
        if let Some(axis_x) = self.mirror_axis_x {
            let mirror_x = 2 * axis_x - pos.x;
            return Some(GridPos::new(mirror_x, pos.y));
        }
        if let Some(axis_y) = self.mirror_axis_y {
            let mirror_y = 2 * axis_y - pos.y;
            return Some(GridPos::new(pos.x, mirror_y));
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn to_delta(self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

