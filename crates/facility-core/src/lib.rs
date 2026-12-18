//! Pure-Rust resident services & visit-checklist engine.
//! Listing metadata is from Google Maps; service items are SAMPLE content.

pub const NAME: &str = "IQ CITY FACILITY OFFICE";
pub const CATEGORY: &str = "Non-profit organization";
pub const HOURS: &str = "9 AM - 6 PM";
pub const PLUS_CODE: &str = "H89M+PR Durgapur, West Bengal";
pub const RATING: &str = "3.3";
pub const ADDRESS: &str = "Sovapur, Bijra, Road, P.O, Jemua, Durgapur, West Bengal 713205";

#[derive(Debug, Clone, PartialEq)]
pub struct FacilityService {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub desk: &'static str,
    pub note: &'static str,
}

pub const SERVICES: &[FacilityService] = &[
    FacilityService {
        id: 1,
        name: "Plumbing & Water Supply",
        category: "Maintenance",
        desk: "Helpdesk Counter A",
        note: "Leakage, pressure, and pipeline requests.",
    },
    FacilityService {
        id: 2,
        name: "Electrical & Power Backup",
        category: "Utilities",
        desk: "Utilities Desk",
        note: "Meter checks, DG backup, and common lighting.",
    },
    FacilityService {
        id: 3,
        name: "Lift & Common Area Upkeep",
        category: "Maintenance",
        desk: "Helpdesk Counter A",
        note: "Elevator servicing and lobby upkeep.",
    },
    FacilityService {
        id: 4,
        name: "Housekeeping & Waste Collection",
        category: "Utilities",
        desk: "Sanitation Desk",
        note: "Daily tower cleaning and waste pickup.",
    },
    FacilityService {
        id: 5,
        name: "Gate Pass & Visitor Access",
        category: "Security",
        desk: "Security Desk",
        note: "Resident ID cards and visitor gate passes.",
    },
    FacilityService {
        id: 6,
        name: "Vehicle & Parking Sticker",
        category: "Security",
        desk: "Security Desk",
        note: "Two-wheeler and four-wheeler sticker issue.",
    },
    FacilityService {
        id: 7,
        name: "Clubhouse & Sports Booking",
        category: "Community",
        desk: "Community Desk",
        note: "Hall, court, and community space slots.",
    },
    FacilityService {
        id: 8,
        name: "Move-In / Move-Out NOC",
        category: "Community",
        desk: "Admin Counter",
        note: "Shifting clearance and tenant registration.",
    },
];

/// Services filtered by category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static FacilityService> {
    SERVICES
        .iter()
        .filter(|s| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || s.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// Counts valid selected service IDs in a comma-separated list, ignoring invalid/unknown IDs.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if SERVICES.iter().any(|s| s.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON array of facility services for a category.
pub fn services_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"desk\":\"{}\",\"note\":\"{}\"}}",
                s.id,
                esc(s.name),
                esc(s.category),
                esc(s.desk),
                esc(s.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_directory() {
        assert_eq!(by_category("All").len(), SERVICES.len());
        assert_eq!(by_category("").len(), SERVICES.len());
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("security").len(), 2);
        assert_eq!(by_category("MAINTENANCE").len(), 2);
        assert!(by_category("unknown").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for s in SERVICES {
            assert_eq!(SERVICES.iter().filter(|t| t.id == s.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,3,3,8"), 3);
        assert_eq!(checklist_count("99,bad,,5"), 1);
        assert_eq!(checklist_count(""), 0);
    }

    #[test]
    fn json_shape() {
        let j = services_json("Security");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"name\":\"Gate Pass & Visitor Access\""));
        assert_eq!(services_json("none"), "[]");
    }

    #[test]
    fn listing_details_from_maps() {
        assert_eq!(NAME, "IQ CITY FACILITY OFFICE");
        assert_eq!(HOURS, "9 AM - 6 PM");
        assert_eq!(RATING, "3.3");
        assert!(ADDRESS.contains("Jemua") && ADDRESS.contains("713205"));
    }
}
