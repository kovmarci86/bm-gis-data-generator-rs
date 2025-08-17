#![no_std]

pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated_bm_data.rs"));
}

pub use generated::{
    BOUNDING_BOX, CITY_BLOCKS, CPNS, PLAZAS, STREET_LINES, STREET_OUTLINES, TOILETS, TRASH_FENCE,
};