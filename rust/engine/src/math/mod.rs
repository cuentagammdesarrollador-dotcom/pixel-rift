pub mod vec2 {
    pub type Vec2 = glam::Vec2;
}

pub mod rect {
    use super::vec2::Vec2;

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Rect {
        pub min: Vec2,
        pub max: Vec2,
    }

    impl Rect {
        pub fn new(min: Vec2, max: Vec2) -> Self {
            Self { min, max }
        }

        pub fn intersects(&self, other: &Rect) -> bool {
            self.min.x < other.max.x &&
            self.max.x > other.min.x &&
            self.min.y < other.max.y &&
            self.max.y > other.min.y
        }

        pub fn contains_point(&self, point: Vec2) -> bool {
            point.x >= self.min.x && point.x <= self.max.x &&
            point.y >= self.min.y && point.y <= self.max.y
        }
    }
}
