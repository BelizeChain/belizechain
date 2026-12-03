//! Geographic bounds for Belize.
//!
//! # What this is, and what it is not
//!
//! This is a **bounding box**, not a border. It rejects coordinates that cannot
//! be in Belize — Florida, Europe, an uninitialised `(0, 0)` — and accepts
//! everything inside a rectangle drawn around the country.
//!
//! It therefore does **not** prove a coordinate is in Belize. A point inside the
//! box can still be in the sea, or across the Guatemalan border in the Petén. It
//! is a cheap prefilter, and every comment or error message that claims more than
//! that is wrong.
//!
//! # Why it exists
//!
//! `MeshNodes` and `update_node_location` previously validated against
//! `±90°` latitude and `±180°` longitude — the whole planet — while the comment
//! above the check claimed Belize bounds. The comment promised a border the code
//! did not enforce, so a node could register anywhere on Earth and be counted as
//! Belizean coverage. Anything that later treats "registered mesh node" as
//! evidence of presence depends on this box being real.
//!
//! # Trust
//!
//! Coordinates are **self-reported by the node owner** and there is nothing in
//! this module that can change that. A bounded box stops garbage; it does not
//! stop a liar. Treat mesh location as a hint, never as proof, and use the
//! proximity pallet's attestations when a decision needs to be defensible.

/// Latitude of Belize's southernmost extent, scaled by 1e7.
///
/// Punta Gorda / the Guatemalan border, ~15.89°N.
pub const BELIZE_MIN_LATITUDE: i32 = 158_800_000;

/// Latitude of Belize's northernmost extent, scaled by 1e7.
///
/// The Corozal / Mexican border, ~18.50°N.
pub const BELIZE_MAX_LATITUDE: i32 = 185_000_000;

/// Longitude of Belize's westernmost extent, scaled by 1e7.
///
/// The Guatemalan border, ~-89.23°W.
pub const BELIZE_MIN_LONGITUDE: i32 = -892_300_000;

/// Longitude of Belize's easternmost extent, scaled by 1e7.
///
/// Deliberately further east than the mainland (~-87.50°W) so the cayes and
/// atolls — Lighthouse Reef, Glover's Reef, Turneffe — are inside the box. A
/// tighter bound would reject a node on a legitimate island.
pub const BELIZE_MAX_LONGITUDE: i32 = -875_000_000;

/// Whether a coordinate falls inside Belize's bounding box.
///
/// See the module docs: inside the box is necessary, not sufficient.
pub fn is_within_belize(latitude: i32, longitude: i32) -> bool {
    (BELIZE_MIN_LATITUDE..=BELIZE_MAX_LATITUDE).contains(&latitude)
        && (BELIZE_MIN_LONGITUDE..=BELIZE_MAX_LONGITUDE).contains(&longitude)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn belize_city_is_inside() {
        // ~17.50°N, 88.19°W — Belize City.
        assert!(is_within_belize(175_000_000, -881_900_000));
    }

    #[test]
    fn belmopan_is_inside() {
        // ~17.25°N, 88.77°W — the capital, in Cayo.
        assert!(is_within_belize(172_500_000, -887_700_000));
    }

    #[test]
    fn puntagorda_is_inside() {
        // ~16.10°N, 88.81°W — the southernmost town.
        assert!(is_within_belize(161_000_000, -888_100_000));
    }

    #[test]
    fn corozal_is_inside() {
        // ~18.39°N, 88.39°W — the northernmost town.
        assert!(is_within_belize(183_900_000, -883_900_000));
    }

    #[test]
    fn atolls_east_of_the_mainland_are_inside() {
        // Lighthouse Reef is around 17.3°N, 87.6°W — east of the mainland, and a
        // legitimate place for a node. This is why the eastern bound is generous.
        assert!(is_within_belize(173_000_000, -876_000_000));
    }

    /// The exact bug this module was written to fix: the old check accepted the
    /// whole planet, so anywhere on Earth could register as Belizean coverage.
    #[test]
    fn foreign_coordinates_are_rejected() {
        // Miami 25.76°N, 80.19°W.
        assert!(!is_within_belize(257_600_000, -801_900_000));
        // London 51.51°N, 0.13°W.
        assert!(!is_within_belize(515_100_000, -1_300_000));
        // Sydney -33.87°S, 151.21°E.
        assert!(!is_within_belize(-338_700_000, 1_512_100_000));
    }

    #[test]
    fn uninitialised_coordinates_are_rejected() {
        // A device with no GPS fix reports 0,0 — the Gulf of Guinea. Inside the
        // old ±90/±180 check, outside this one.
        assert!(!is_within_belize(0, 0));
    }

    /// Guatemala's Petén is west of the Belizean border. A coordinate there must
    /// fail — this is the case a box catches and a polygon would catch more
    /// precisely.
    #[test]
    fn just_west_of_the_border_is_rejected() {
        // ~16.9°N, 89.4°W — Flores, Petén.
        assert!(!is_within_belize(169_000_000, -894_000_000));
    }

    /// Honest limitation, asserted so it cannot be quietly forgotten: a point
    /// inside the box is not proof of being in Belize.
    #[test]
    fn the_box_is_not_a_border() {
        // ~16.5°N, 89.1°W is inside the box but across the Guatemalan border.
        // If this ever starts returning false, the box has become a polygon and
        // the module docs need rewriting.
        assert!(is_within_belize(165_000_000, -891_000_000));
    }

    #[test]
    fn bounds_are_inclusive() {
        assert!(is_within_belize(BELIZE_MIN_LATITUDE, BELIZE_MIN_LONGITUDE));
        assert!(is_within_belize(BELIZE_MAX_LATITUDE, BELIZE_MAX_LONGITUDE));
        assert!(!is_within_belize(BELIZE_MIN_LATITUDE - 1, 0));
        assert!(!is_within_belize(BELIZE_MAX_LATITUDE + 1, 0));
    }
}
