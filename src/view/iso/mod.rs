//! Vista isométrica: projeta a malha 3D em ortográfica, sombreia em poucos tons e rasteriza
//! por software com z-buffer, na resolução baixa da cena (o pixel de arte). A ordem de desenho
//! não importa: cada pixel fica com a superfície mais próxima.

mod mesh;
mod raster;
mod renderer;
mod scene;

pub use renderer::Iso;
