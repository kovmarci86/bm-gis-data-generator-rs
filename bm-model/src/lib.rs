#![no_std]

#[derive(Debug, Clone, PartialEq)]
pub struct StreetLine {
    pub name: &'static str,
    pub street_type: StreetType,
    pub coordinates: &'static [[f32; 2]],
}

#[derive(Debug, Clone, PartialEq)]
pub enum StreetType {
    Radial,
    Arc,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Toilet {
    pub location: [f32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrashFence {
    pub coordinates: &'static [[f32; 2]],
}

#[derive(Debug, Clone, PartialEq)]
pub struct CityBlock {
    pub coordinates: &'static [[f32; 2]],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cpn {
    pub name: &'static str,
    pub location: [f32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plaza {
    pub name: &'static str,
    pub coordinates: &'static [[f32; 2]],
}

#[derive(Debug, Clone, PartialEq)]
pub struct StreetOutline {
    pub coordinates: &'static [[f32; 2]],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}