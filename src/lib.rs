//! Efficient implementations for calculating geometry data for game assets using [glam](https://crates.io/crates/glam).
//!
//! Most functions support any type implementing [IntoVec3A].
//! This allows [glam::Vec3A] and [glam::Vec4] to have identical performance.
//! Using [glam::Vec3] will have slightly reduced performance due to conversions to aligned types.

pub use glam;

pub mod bounding;
pub mod ffi;
pub mod vectors;

/// Conversion into [glam::Vec3A], including truncating the `w` component from [glam::Vec4].
pub trait IntoVec3A {
    /// Converts `self` into a [glam::Vec3A].
    fn into_vec3a(self) -> glam::Vec3A;
}

impl IntoVec3A for glam::Vec3A {
    #[inline(always)]
    fn into_vec3a(self) -> glam::Vec3A {
        self
    }
}

impl IntoVec3A for glam::Vec3 {
    #[inline(always)]
    fn into_vec3a(self) -> glam::Vec3A {
        glam::Vec3A::from(self)
    }
}

impl IntoVec3A for glam::Vec4 {
    #[inline(always)]
    fn into_vec3a(self) -> glam::Vec3A {
        glam::Vec3A::from_vec4(self)
    }
}

impl IntoVec3A for [f32; 3] {
    #[inline(always)]
    fn into_vec3a(self) -> glam::Vec3A {
        glam::Vec3A::from(self)
    }
}

impl IntoVec3A for (f32, f32, f32) {
    #[inline(always)]
    fn into_vec3a(self) -> glam::Vec3A {
        glam::Vec3A::from(self)
    }
}

impl IntoVec3A for (glam::Vec2, f32) {
    #[inline(always)]
    fn into_vec3a(self) -> glam::Vec3A {
        glam::Vec3A::from(self)
    }
}

impl IntoVec3A for glam::BVec3 {
    #[inline(always)]
    fn into_vec3a(self) -> glam::Vec3A {
        glam::Vec3A::from(self)
    }
}

impl IntoVec3A for glam::BVec3A {
    #[inline(always)]
    fn into_vec3a(self) -> glam::Vec3A {
        glam::Vec3A::from(self)
    }
}
