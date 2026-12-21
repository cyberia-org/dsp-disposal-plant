//! Pure-Rust municipal/township disposal overview modules, checklist, and listing
//! metadata for DSP Disposal Plant, Durgapur.
//! Facility details are from Google Maps; module cards are standard process overviews.

pub const NAME: &str = "DSP Disposal Plant";
pub const CATEGORY: &str = "Government office";
pub const ADDRESS: &str = "H87P+HGC, B-Zone, Durgapur, West Bengal 713205";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/Hc3Ektiqy1WUHQp2A";
pub const HERO_IMAGE: &str = "assets/site-960.jpg";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Collection & Intake",
    "Treatment & Screening",
    "Environmental Compliance",
    "Township Access",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleItem {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const MODULES: &[ModuleItem] = &[
    ModuleItem {
        id: 1,
        name: "Township Effluent Trunk Collection",
        category: "Collection & Intake",
        note: "Gravity trunk lines convey B-Zone township wastewater to the intake well.",
    },
    ModuleItem {
        id: 2,
        name: "Wet-Well Pumping & Flow Equalization",
        category: "Collection & Intake",
        note: "Balancing tanks regulate peak flow surges prior to primary treatment.",
    },
    ModuleItem {
        id: 3,
        name: "Mechanical Bar Screening & Grit Removal",
        category: "Treatment & Screening",
        note: "Screens and grit chambers separate coarse solids and heavy mineral grit.",
    },
    ModuleItem {
        id: 4,
        name: "Primary Clarifiers & Sludge Handling",
        category: "Treatment & Screening",
        note: "Settling basins clarify effluent while thickened sludge is routed safely.",
    },
    ModuleItem {
        id: 5,
        name: "Discharge Quality & Canal Monitoring",
        category: "Environmental Compliance",
        note: "Routine BOD, COD, TSS, and pH checks before canal channel discharge.",
    },
    ModuleItem {
        id: 6,
        name: "Odor Control & Greenbelt Buffer",
        category: "Environmental Compliance",
        note: "Vegetated perimeter buffer zones surrounding the B-Zone facility corridor.",
    },
    ModuleItem {
        id: 7,
        name: "B-Zone Bridge & Service Road Access",
        category: "Township Access",
        note: "Accessible via the TBM-9 bridge and canal approach road at H87P+HGC.",
    },
    ModuleItem {
        id: 8,
        name: "Municipal Utility & Safety Coordination",
        category: "Township Access",
        note: "Adjacent to DSP Sewage Treatment Plant and Durgapur Water Treatment Plant.",
    },
];

/// Filters disposal facility modules by category ("All" or empty returns all) and query.
pub fn filter_modules(category: &str, query: &str) -> Vec<&'static ModuleItem> {
    let q = query.trim().to_ascii_lowercase();
    MODULES
        .iter()
        .filter(|m| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || m.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            m.name.to_ascii_lowercase().contains(&q)
                || m.category.to_ascii_lowercase().contains(&q)
                || m.note.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching facility modules.
pub fn modules_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_modules(category, query)
        .iter()
        .map(|m| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                m.id,
                esc(m.name),
                esc(m.category),
                esc(m.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Counts unique valid module IDs in a comma-separated checklist.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if MODULES.iter().any(|m| m.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

/// Returns `{"count":N}` for the given comma-separated checklist IDs.
pub fn checklist_summary_json(ids_csv: &str) -> String {
    format!("{{\"count\":{}}}", checklist_count(ids_csv))
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns verified Google Maps listing metadata as JSON.
pub fn listing_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"category\":\"{}\",\"address\":\"{}\",\"maps_url\":\"{}\",\"hero_image\":\"{}\"}}",
        esc(NAME),
        esc(CATEGORY),
        esc(ADDRESS),
        esc(MAPS_URL),
        esc(HERO_IMAGE)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_list() {
        assert_eq!(filter_modules("All", "").len(), MODULES.len());
        assert_eq!(filter_modules("", "").len(), MODULES.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_modules("collection & intake", "").len(), 2);
        assert_eq!(filter_modules("TREATMENT & SCREENING", "").len(), 2);
        assert_eq!(filter_modules("Environmental Compliance", "").len(), 2);
        assert_eq!(filter_modules("Township Access", "").len(), 2);
        assert_eq!(filter_modules("All", "tbm-9").len(), 1);
        assert!(filter_modules("Collection & Intake", "tbm-9").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for m in MODULES {
            assert_eq!(MODULES.iter().filter(|x| x.id == m.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,4,4,8"), 3);
        assert_eq!(checklist_count("99,bad,,2"), 1);
        assert_eq!(checklist_count(""), 0);
        assert_eq!(checklist_summary_json("3,5"), "{\"count\":2}");
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Environmental Compliance"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }

    #[test]
    fn listing_details_from_maps() {
        let meta = listing_meta_json();
        assert!(meta.contains("DSP Disposal Plant"));
        assert!(meta.contains("assets/site-960.jpg"));
        assert!(ADDRESS.contains("H87P+HGC") && ADDRESS.contains("713205"));
        assert!(MAPS_URL.starts_with("https://maps.app.goo.gl/"));
    }
}
