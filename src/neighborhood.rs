//! Mahalle sınırı ile koordinatı birlikte değerlendirir. Ham portföy kaydı değiştirilmez.
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::OnceLock;

type Polygon = Vec<Vec<[f64; 2]>>;

#[derive(Deserialize)]
struct Place {
    name: String,
    district: String,
    point: [f64; 2],
    polygons: Vec<Polygon>,
}

fn normalize(value: &str) -> String {
    let lower = value.to_lowercase().replace(['ı', 'İ'], "i").replace('ş', "s").replace('ğ', "g")
        .replace('ü', "u").replace('ö', "o").replace('ç', "c");
    let clean = lower.trim().trim_end_matches('.');
    let clean = clean.strip_suffix(" mahallesi").or_else(|| clean.strip_suffix(" mah")).unwrap_or(clean);
    clean.chars().filter(|c| c.is_alphanumeric()).collect()
}

fn places() -> &'static [Place] {
    static PLACES: OnceLock<Vec<Place>> = OnceLock::new();
    PLACES.get_or_init(|| serde_json::from_str(include_str!("../assets/mugla-locations.json")).expect("Muğla mahalle konum verisi"))
}

fn in_ring(point: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let [x, y] = point;
    let mut inside = false;
    for edge in ring.windows(2) {
        let [a, b] = [edge[0], edge[1]];
        let cross = (x-a[0])*(b[1]-a[1])-(y-a[1])*(b[0]-a[0]);
        if cross.abs() < 1e-10 && x >= a[0].min(b[0])-1e-10 && x <= a[0].max(b[0])+1e-10
            && y >= a[1].min(b[1])-1e-10 && y <= a[1].max(b[1])+1e-10 { return true; }
        if (a[1] > y) != (b[1] > y) && x < (b[0]-a[0])*(y-a[1])/(b[1]-a[1])+a[0] {
            inside = !inside;
        }
    }
    inside
}

fn contains(point: [f64; 2], polygons: &[Polygon]) -> bool {
    polygons.iter().any(|rings| rings.first().is_some_and(|outer| in_ring(point, outer))
        && !rings.iter().skip(1).any(|hole| in_ring(point, hole)))
}

#[derive(Clone, Debug)]
pub struct Location {
    pub lat: f64,
    pub lon: f64,
    pub kind: &'static str,
    pub reason: &'static str,
}

pub fn resolve(district: &str, neighborhood: &str, lat: Option<f64>, lon: Option<f64>) -> Option<Location> {
    let key = (normalize(district), normalize(neighborhood));
    let place = places().iter().find(|p| normalize(&p.district)==key.0 && normalize(&p.name)==key.1);
    let given = lat.zip(lon).filter(|(a,b)| a.is_finite() && b.is_finite() && a.abs()<=90.0 && b.abs()<=180.0);
    let Some(place) = place else {
        return given.map(|(lat,lon)| Location { lat,lon,kind:"unverified",reason:"unknown_neighborhood" });
    };
    let reason = match given {
        None if lat.is_none() && lon.is_none() => "missing_coordinates",
        None => "invalid_coordinates",
        Some((a,b)) if !place.polygons.is_empty() && contains([b,a], &place.polygons) => {
            return Some(Location { lat:a,lon:b,kind:"coordinate",reason:"inside_neighborhood" });
        }
        Some(_) if place.polygons.is_empty() => "boundary_unavailable",
        Some(_) => "outside_neighborhood",
    };
    Some(Location { lat:place.point[1],lon:place.point[0],kind:"neighborhood",reason })
}

pub fn decorate_rows(rows: Vec<Value>) -> Vec<Value> {
    rows.into_iter().map(|mut row| {
        let district = row["district"].as_str().unwrap_or("");
        let name = row["neighborhood"].as_str().unwrap_or("");
        let location = resolve(district,name,row["lat"].as_f64(),row["lon"].as_f64());
        row["original_lat"] = row["lat"].clone();
        row["original_lon"] = row["lon"].clone();
        if let Some(location) = location {
            row["lat"] = json!(location.lat); row["lon"] = json!(location.lon);
            row["location_kind"] = json!(location.kind); row["location_reason"] = json!(location.reason);
        } else {
            row["lat"] = Value::Null; row["lon"] = Value::Null;
            row["location_kind"] = json!("unavailable"); row["location_reason"] = json!("unknown_neighborhood");
        }
        row
    }).collect()
}

pub fn reason_text(reason: &str) -> &'static str {
    match reason {
        "outside_neighborhood" => "Girilen koordinat seçilen mahallenin dışında; yaklaşık mahalle merkezi gösteriliyor.",
        "boundary_unavailable" => "Mahalle sınır verisi bulunmadığından koordinat doğrulanamadı; yaklaşık mahalle merkezi gösteriliyor.",
        "missing_coordinates" => "Koordinat girilmemiş; yaklaşık mahalle merkezi gösteriliyor.",
        "invalid_coordinates" => "Koordinat geçersiz; yaklaşık mahalle merkezi gösteriliyor.",
        "inside_neighborhood" => "Koordinat seçilen mahallenin sınırları içinde.",
        _ => "Bu mahalle için sınır veya merkez verisi bulunamadı; konum doğrulanamadı.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_inside_and_replaces_outside_with_approximate_neighborhood() {
        let inside=resolve("Fethiye","Patlangıç",Some(36.617760),Some(29.144587)).unwrap();
        assert_eq!(inside.kind,"coordinate");
        let outside=resolve("FETHİYE","PATLANGIÇ MAH.",Some(36.0),Some(37.0)).unwrap();
        assert_eq!((outside.kind,outside.reason),("neighborhood","outside_neighborhood"));
        assert!(outside.lon>29.0 && outside.lon<29.3 && outside.lat>36.5 && outside.lat<36.8);
    }

    #[test]
    fn missing_coordinates_and_unverifiable_boundaries_use_neighborhood_center() {
        let missing=resolve("Fethiye","Patlangıç Mahallesi",None,None).unwrap();
        assert_eq!((missing.kind,missing.reason),("neighborhood","missing_coordinates"));
        let village=resolve("Seydikemer","Güneşli",Some(36.0),Some(34.0)).unwrap();
        assert_eq!(village.kind,"neighborhood");
        assert!((village.lat-36.568774).abs()<1e-5 && (village.lon-29.388736).abs()<1e-5);
        assert_eq!(village.reason,"boundary_unavailable");
        assert!(resolve("Fethiye","Bilinmeyen Mahalle",None,None).is_none());
        assert_eq!(resolve("Fethiye","Bilinmeyen Mahalle",Some(36.6),Some(29.1)).unwrap().kind,"unverified");
    }

    #[test]
    fn polygon_holes_edges_and_disjoint_parts_are_checked() {
        let square=vec![[0.,0.],[10.,0.],[10.,10.],[0.,10.],[0.,0.]];
        let hole=vec![[4.,4.],[6.,4.],[6.,6.],[4.,6.],[4.,4.]];
        let shape=vec![vec![square,hole]];
        assert!(contains([2.,2.],&shape)); assert!(!contains([5.,5.],&shape));
        assert!(contains([0.,5.],&shape)); assert!(!contains([15.,5.],&shape));
        assert!(!contains([0.,0.],&[]));
    }

    #[test]
    fn map_projection_preserves_original_values_and_includes_missing_locations() {
        let rows=decorate_rows(vec![json!({"district":"Fethiye","neighborhood":"Patlangıç","lat":36.0,"lon":37.0}),
            json!({"district":"Seydikemer","neighborhood":"Güneşli","lat":null,"lon":null})]);
        assert_eq!(rows[0]["original_lon"],37.0);
        assert_eq!(rows[0]["location_kind"],"neighborhood");
        assert!(rows[1]["lat"].as_f64().is_some());
    }

    #[test]
    fn bundled_centers_are_inside_their_boundaries_when_available() {
        assert!(places().len()>500);
        for place in places() {
            assert!(place.point.iter().all(|v|v.is_finite()));
            if !place.polygons.is_empty() { assert!(contains(place.point,&place.polygons),"{} {}",place.district,place.name); }
        }
    }
}
