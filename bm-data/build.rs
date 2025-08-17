use quote::quote;
use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    let gis_data_path = check_out_bm_gis_data().expect("Cannot checkout bm data");
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;

    let mut update_bbox = |x: f64, y: f64| {
        min_x = min_x.min(x as f32);
        min_y = min_y.min(y as f32);
        max_x = max_x.max(x as f32);
        max_y = max_y.max(y as f32);
    };

    // Street Lines
    let street_lines_geojson_str =
        fs::read_to_string(format!("{gis_data_path}/2025/GeoJSON/street_lines.geojson"))
            .expect(format!("Failed to read street_lines.geojson: {gis_data_path:?}").as_str());
    let street_lines_geojson: geojson::GeoJson =
        street_lines_geojson_str.parse().expect("Failed to parse street_lines.geojson");

    let mut street_lines = Vec::new();
    if let geojson::GeoJson::FeatureCollection(collection) = street_lines_geojson {
        for feature in collection.features {
            if let Some(ref geometry) = feature.geometry {
                if let geojson::Value::LineString(coordinates) = &geometry.value {
                    for coord in coordinates {
                        update_bbox(coord[0], coord[1]);
                    }
                    let name = feature.property("name").and_then(|v| v.as_str()).unwrap_or("");
                    let street_type_str = feature.property("type").and_then(|v| v.as_str()).unwrap_or("");
                    let street_type = match street_type_str {
                        "radial" => quote! { bm_model::StreetType::Radial },
                        "arc" => quote! { bm_model::StreetType::Arc },
                        _ => continue,
                    };
                    let coords: Vec<_> = coordinates.iter().map(|c| {
                        let x = c[0] as f32;
                        let y = c[1] as f32;
                        quote! { [ #x, #y ] }
                    }).collect();
                    street_lines.push(quote! {
                        bm_model::StreetLine {
                            name: #name,
                            street_type: #street_type,
                            coordinates: &[#(#coords),*],
                        }
                    });
                }
            }
        }
    }

    // Toilets
    let toilets_geojson_str =
        fs::read_to_string(format!("{gis_data_path}/2025/GeoJSON/toilets.geojson"))
            .expect("Failed to read toilets.geojson");
    let toilets_geojson: geojson::GeoJson =
        toilets_geojson_str.parse().expect("Failed to parse toilets.geojson");

    let mut toilets = Vec::new();
    if let geojson::GeoJson::FeatureCollection(collection) = toilets_geojson {
        for feature in collection.features {
            if let Some(ref geometry) = feature.geometry {
                if let geojson::Value::Polygon(coordinates) = &geometry.value {
                    let (mut sum_x, mut sum_y, mut count) = (0.0, 0.0, 0);
                    for ring in coordinates {
                        for coord in ring {
                            update_bbox(coord[0], coord[1]);
                            sum_x += coord[0];
                            sum_y += coord[1];
                            count += 1;
                        }
                    }
                    let center_x = (sum_x / count as f64) as f32;
                    let center_y = (sum_y / count as f64) as f32;
                    toilets.push(quote! {
                        bm_model::Toilet {
                            location: [ #center_x, #center_y ],
                        }
                    });
                }
            }
        }
    }

    // Trash Fence
    let trash_fence_geojson_str =
        fs::read_to_string(format!("{gis_data_path}/2025/GeoJSON/trash_fence.geojson"))
            .expect("Failed to read trash_fence.geojson");
    let trash_fence_geojson: geojson::GeoJson =
        trash_fence_geojson_str.parse().expect("Failed to parse trash_fence.geojson");

    let mut trash_fence_coords = Vec::new();
    if let geojson::GeoJson::FeatureCollection(collection) = trash_fence_geojson {
        if let Some(feature) = collection.features.into_iter().next() {
            if let Some(geometry) = feature.geometry {
                if let geojson::Value::Polygon(coordinates) = geometry.value {
                    if let Some(ring) = coordinates.into_iter().next() {
                        for coord in &ring {
                            update_bbox(coord[0], coord[1]);
                        }
                        for coord in ring {
                            let x = coord[0] as f32;
                            let y = coord[1] as f32;
                            trash_fence_coords.push(quote! { [ #x, #y ] });
                        }
                    }
                }
            }
        }
    }

    // City Blocks
    let city_blocks_geojson_str =
        fs::read_to_string(format!("{gis_data_path}/2025/GeoJSON/city_blocks.geojson"))
            .expect("Failed to read city_blocks.geojson");
    let city_blocks_geojson: geojson::GeoJson =
        city_blocks_geojson_str.parse().expect("Failed to parse city_blocks.geojson");
    
    let mut city_blocks = Vec::new();
    if let geojson::GeoJson::FeatureCollection(collection) = city_blocks_geojson {
        for feature in collection.features {
            if let Some(ref geometry) = feature.geometry {
                if let geojson::Value::Polygon(coordinates) = &geometry.value {
                    if let Some(ring) = coordinates.iter().next() {
                        for coord in ring {
                            update_bbox(coord[0], coord[1]);
                        }
                        let coords: Vec<_> = ring.iter().map(|c| {
                            let x = c[0] as f32;
                            let y = c[1] as f32;
                            quote! { [ #x, #y ] }
                        }).collect();
                        city_blocks.push(quote! {
                            bm_model::CityBlock {
                                coordinates: &[#(#coords),*],
                            }
                        });
                    }
                }
            }
        }
    }

    // CPNs
    let cpns_geojson_str =
        fs::read_to_string(format!("{gis_data_path}/2025/GeoJSON/cpns.geojson"))
            .expect("Failed to read cpns.geojson");
    let cpns_geojson: geojson::GeoJson =
        cpns_geojson_str.parse().expect("Failed to parse cpns.geojson");

    let mut cpns = Vec::new();
    if let geojson::GeoJson::FeatureCollection(collection) = cpns_geojson {
        for feature in collection.features {
            if let Some(ref geometry) = feature.geometry {
                if let geojson::Value::Point(coordinates) = &geometry.value {
                    update_bbox(coordinates[0], coordinates[1]);
                    let name = feature.property("NAME").and_then(|v| v.as_str()).unwrap_or("");
                    let x = coordinates[0] as f32;
                    let y = coordinates[1] as f32;
                    cpns.push(quote! {
                        bm_model::Cpn {
                            name: #name,
                            location: [ #x, #y ],
                        }
                    });
                }
            }
        }
    }

    // Plazas
    let plazas_geojson_str =
        fs::read_to_string(format!("{gis_data_path}/2025/GeoJSON/plazas.geojson"))
            .expect("Failed to read plazas.geojson");
    let plazas_geojson: geojson::GeoJson =
        plazas_geojson_str.parse().expect("Failed to parse plazas.geojson");

    let mut plazas = Vec::new();
    if let geojson::GeoJson::FeatureCollection(collection) = plazas_geojson {
        for feature in collection.features {
            if let Some(ref geometry) = feature.geometry {
                if let geojson::Value::Polygon(coordinates) = &geometry.value {
                    let name = feature.property("Name").and_then(|v| v.as_str()).unwrap_or("");
                    if let Some(ring) = coordinates.iter().next() {
                        for coord in ring {
                            update_bbox(coord[0], coord[1]);
                        }
                        let coords: Vec<_> = ring.iter().map(|c| {
                            let x = c[0] as f32;
                            let y = c[1] as f32;
                            quote! { [ #x, #y ] }
                        }).collect();
                        plazas.push(quote! {
                            bm_model::Plaza {
                                name: #name,
                                coordinates: &[#(#coords),*],
                            }
                        });
                    }
                }
            }
        }
    }

    // Street Outlines
    let street_outlines_geojson_str =
        fs::read_to_string(format!("{gis_data_path}/2025/GeoJSON/street_outlines.geojson"))
            .expect("Failed to read street_outlines.geojson");
    let street_outlines_geojson: geojson::GeoJson =
        street_outlines_geojson_str.parse().expect("Failed to parse street_outlines.geojson");

    let mut street_outlines = Vec::new();
    if let geojson::GeoJson::FeatureCollection(collection) = street_outlines_geojson {
        for feature in collection.features {
            if let Some(ref geometry) = feature.geometry {
                if let geojson::Value::Polygon(coordinates) = &geometry.value {
                    if let Some(ring) = coordinates.iter().next() {
                        for coord in ring {
                            update_bbox(coord[0], coord[1]);
                        }
                        let coords: Vec<_> = ring.iter().map(|c| {
                            let x = c[0] as f32;
                            let y = c[1] as f32;
                            quote! { [ #x, #y ] }
                        }).collect();
                        street_outlines.push(quote! {
                            bm_model::StreetOutline {
                                coordinates: &[#(#coords),*],
                            }
                        });
                    }
                }
            }
        }
    }

    let dest_path = Path::new(&env::var("OUT_DIR").unwrap()).join("generated_bm_data.rs");
    let mut file = fs::File::create(&dest_path).expect("Failed to create file");

    let generated_code = quote! {
        pub const STREET_LINES: &[bm_model::StreetLine] = &[
            #(#street_lines),*
        ];
        pub const TOILETS: &[bm_model::Toilet] = &[
            #(#toilets),*
        ];
        pub const TRASH_FENCE: &[[f32; 2]] = &[
            #(#trash_fence_coords),*
        ];
        pub const CITY_BLOCKS: &[bm_model::CityBlock] = &[
            #(#city_blocks),*
        ];
        pub const CPNS: &[bm_model::Cpn] = &[
            #(#cpns),*
        ];
        pub const PLAZAS: &[bm_model::Plaza] = &[
            #(#plazas),*
        ];
        pub const STREET_OUTLINES: &[bm_model::StreetOutline] = &[
            #(#street_outlines),*
        ];
        pub const BOUNDING_BOX: bm_model::BoundingBox = bm_model::BoundingBox {
            min_x: #min_x,
            min_y: #min_y,
            max_x: #max_x,
            max_y: #max_y,
        };
    };

    write!(file, "{}", generated_code).unwrap();

    println!("cargo:rerun-if-changed={gis_data_path}/2025/GeoJSON/street_lines.geojson");
    println!("cargo:rerun-if-changed={gis_data_path}/2025/GeoJSON/toilets.geojson");
    println!("cargo:rerun-if-changed={gis_data_path}/2025/GeoJSON/trash_fence.geojson");
    println!("cargo:rerun-if-changed={gis_data_path}/2025/GeoJSON/city_blocks.geojson");
    println!("cargo:rerun-if-changed={gis_data_path}/2025/GeoJSON/cpns.geojson");
    println!("cargo:rerun-if-changed={gis_data_path}/2025/GeoJSON/plazas.geojson");
    println!("cargo:rerun-if-changed={gis_data_path}/2025/GeoJSON/street_outlines.geojson");
    println!("cargo:rerun-if-changed=build.rs");
}

fn check_out_bm_gis_data() -> Result<String, String> {
    let out_dir = env::var("OUT_DIR").unwrap();
    let repo_url = "https://github.com/burningmantech/innovate-GIS-data.git";
    let target_dir = format!("{}/bm_gis_data", out_dir);

    // Check if the repository is already cloned to avoid re-cloning on every build
    if !Path::new(&target_dir).exists() {
        let status = std::process::Command::new("git")
            .arg("clone")
            .arg(repo_url)
            .arg(&target_dir)
            .status()
            .map_err(|err| format!("Failed to execute git clone: {}", err))?;

        if !status.success() {
            return Err(format!("git clone failed with status: {:?}", status));
        }
    }

    Ok(target_dir)
}