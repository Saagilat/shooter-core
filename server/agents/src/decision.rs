//! Policy output shared by scripted and future learned policies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Focus {
    Contact { agent: usize, point: [f64; 3] },
    WorldPoint([f64; 3]),
}

impl Focus {
    pub fn point(self) -> [f64; 3] {
        match self {
            Self::Contact { point, .. } | Self::WorldPoint(point) => point,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Decision {
    pub focus: Option<Focus>,
    pub move_toward: Option<[f64; 3]>,
    pub fire: bool,
    pub ads: bool,
    pub crouch: bool,
    pub reload: bool,
    pub lean: i8,
    pub heal: u8,
    pub drone: bool,
    pub sprint: bool,
    pub sneak: bool,
}
