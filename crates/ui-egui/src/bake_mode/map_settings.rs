<<<<<<< HEAD
use super::Edits;
=======
use super::bake_fields::BakeFields;
use super::bake_setting_edits::BakeSettingEdits;
use super::controls::choice;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
use crate::i18n::tr;
use craft::ui::contract::Show as _;
use craft::ui::display::Text;
use egui::Ui;
use serde::Serialize;
use serde_json::{Value, json};
use texturecraft_engine::core::{
    AmbientOcclusionAttenuation, AmbientOcclusionSettings, BackfaceMode, BakedMap, BentNormalSettings, CurvatureMethod, CurvatureSettings, HeightNormalization,
    HeightSettings, IdColorGenerator, IdColorSource, IdSettings, MeshMapSettings, PositionAxis, PositionMode, PositionNormalizationScale, PositionSettings,
    RayDistribution, RaySettings, SelfOcclusion, ThicknessNormalization, ThicknessSettings,
};

/// Most secondary rays a slider offers, as the reference's does (the bake settings command accepts the same)
const MAX_SECONDARY_RAYS: u32 = 256;

/// Smallest distance, radius or divisor a slider offers: the bake settings command's lower limit
const SHORTEST_DISTANCE: f32 = 0.00001;

/// Whether `map` has parameters (and so a Restore Defaults)
pub(super) fn has_parameters(map: BakedMap) -> bool {
    !matches!(map, BakedMap::Normal | BakedMap::WorldNormal | BakedMap::Opacity)
}

/// Draw `map`'s parameters; `restore` sets them back to the defaults. Maps without parameters say so
<<<<<<< HEAD
pub(super) fn show(ui: &mut Ui, edits: &mut Edits, map: BakedMap, settings: &mut MeshMapSettings, restore: bool) -> Option<Value> {
=======
pub(super) fn show(sheet: &mut PropertySheet<'_>, map: BakedMap, settings: &mut MeshMapSettings, restore: bool, edits: &mut BakeSettingEdits) -> Option<Value> {
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    match map {
        BakedMap::Normal | BakedMap::WorldNormal | BakedMap::Opacity => {
            Text::new(tr("No Parameters")).show(ui);
            None
        }
<<<<<<< HEAD
        BakedMap::Id => parameters(ui, edits, "id", &mut settings.id.parameters, restore, id),
        BakedMap::AmbientOcclusion => parameters(ui, edits, "ao", &mut settings.ao.parameters, restore, ambient_occlusion),
        BakedMap::Curvature => parameters(ui, edits, "curvature", &mut settings.curvature.parameters, restore, curvature),
        BakedMap::Position => parameters(ui, edits, "position", &mut settings.position.parameters, restore, position),
        BakedMap::Thickness => parameters(ui, edits, "thickness", &mut settings.thickness.parameters, restore, thickness),
        BakedMap::Height => parameters(ui, edits, "height", &mut settings.height.parameters, restore, height),
        BakedMap::BentNormal => parameters(ui, edits, "bent_normal", &mut settings.bent_normal.parameters, restore, bent_normal),
=======
        BakedMap::Id => parameters(sheet, "id", &mut settings.id.parameters, restore, edits, id),
        BakedMap::AmbientOcclusion => parameters(sheet, "ao", &mut settings.ao.parameters, restore, edits, ambient_occlusion),
        BakedMap::Curvature => parameters(sheet, "curvature", &mut settings.curvature.parameters, restore, edits, curvature),
        BakedMap::Position => parameters(sheet, "position", &mut settings.position.parameters, restore, edits, position),
        BakedMap::Thickness => parameters(sheet, "thickness", &mut settings.thickness.parameters, restore, edits, thickness),
        BakedMap::Height => parameters(sheet, "height", &mut settings.height.parameters, restore, edits, height),
        BakedMap::BentNormal => parameters(sheet, "bent_normal", &mut settings.bent_normal.parameters, restore, edits, bent_normal),
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    }
}

/// A map's controls; on `restore` only its parameters go back to the defaults
fn parameters<T: Default + Serialize>(
    ui: &mut Ui,
    edits: &mut Edits,
    map_key: &str,
    parameters: &mut T,
    restore: bool,
<<<<<<< HEAD
    controls: impl FnOnce(&mut Ui, &mut Edits, &mut T),
) -> Option<Value> {
    controls(ui, edits, parameters);
=======
    edits: &mut BakeSettingEdits,
    controls: impl FnOnce(&mut PropertySheet<'_>, &mut T, &mut BakeFields<'_>),
) -> Option<Value> {
    controls(sheet, parameters, &mut edits.fields(format!("maps.{map_key}.parameters")));
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    if restore {
        *parameters = T::default();
        return Some(json!({"maps": {map_key: {"parameters": parameters}}}));
    }

    None
}

<<<<<<< HEAD
fn id(ui: &mut Ui, edits: &mut Edits, settings: &mut IdSettings) {
    edits.choice(
        ui,
=======
/// Settings that belong to the one above: indented under it, greyed while it rules them out
fn dependent(sheet: &mut PropertySheet<'_>, applies: bool, body: impl FnOnce(&mut PropertySheet<'_>)) {
    sheet.greyed(applies, None, |sheet| sheet.indented(body));
}

fn id(sheet: &mut PropertySheet<'_>, settings: &mut IdSettings, fields: &mut BakeFields<'_>) {
    fields.choice(
        sheet,
        "source",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Color Source"),
        &mut settings.source,
        &[
            (IdColorSource::VertexColor, tr("Vertex Color")),
            (IdColorSource::MaterialColor, tr("Material Color")),
            (IdColorSource::FileId, tr("File ID")),
            (IdColorSource::MeshId, tr("Mesh ID / Polygroup")),
            (IdColorSource::Submesh, tr("Submesh")),
        ],
    );

    // Keep dependent controls visible when disabled
    let generates_colors = matches!(settings.source, IdColorSource::FileId | IdColorSource::MeshId | IdColorSource::Submesh);
<<<<<<< HEAD
    edits.dependent(ui, generates_colors, tr("Generated colors"), |edits, ui| {
        edits.choice(
            ui,
=======
    dependent(sheet, generates_colors, |sheet| {
        fields.choice(
            sheet,
            "generator",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
            tr("Color Generator"),
            &mut settings.generator,
            &[(IdColorGenerator::Random, tr("Random")), (IdColorGenerator::HueShift, tr("Hue Shift")), (IdColorGenerator::Grayscale, tr("Grayscale"))],
        );
    });
}

<<<<<<< HEAD
fn rays(ui: &mut Ui, edits: &mut Edits, settings: &mut RaySettings) {
    edits.integer(ui, tr("Secondary Rays"), &mut settings.rays, 1..=MAX_SECONDARY_RAYS);
    edits.number(ui, tr("Min Occluder Distance"), &mut settings.min_distance, SHORTEST_DISTANCE..=1.0, 5);
    edits.number(
        ui,
=======
fn rays(sheet: &mut PropertySheet<'_>, settings: &mut RaySettings, fields: &mut BakeFields<'_>) {
    fields.integer(sheet, "rays.rays", tr("Secondary Rays"), &mut settings.rays, 1..=MAX_SECONDARY_RAYS);
    fields.number(sheet, "rays.min_distance", tr("Min Occluder Distance"), &mut settings.min_distance, SHORTEST_DISTANCE..=1.0, 5);
    fields.number(
        sheet,
        "rays.max_distance",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Max Occluder Distance"),
        &mut settings.max_distance,
        SHORTEST_DISTANCE..=if settings.relative_to_bounding_box { 1.0 } else { 10.0 },
        5,
    );
<<<<<<< HEAD
    if edits.check(ui, tr("Relative to Bounding Box"), &mut settings.relative_to_bounding_box) && settings.relative_to_bounding_box {
        settings.max_distance = settings.max_distance.min(1.0);
    }
    edits.number(ui, tr("Spread Angle"), &mut settings.spread, 0.0..=180.0, 0);
    edits.choice(ui, tr("Distribution"), &mut settings.distribution, &[(RayDistribution::Uniform, tr("Uniform")), (RayDistribution::Cosine, tr("Cosine"))]);
}

fn backface(ui: &mut Ui, edits: &mut Edits, settings: &mut BackfaceMode) {
    edits.choice(
        ui,
=======
    if fields.check(sheet, "rays.relative_to_bounding_box", tr("Relative to Bounding Box"), &mut settings.relative_to_bounding_box)
        && settings.relative_to_bounding_box
        && !fields.edits_range()
    {
        settings.max_distance = settings.max_distance.min(1.0);
    }
    fields.number(sheet, "rays.spread", tr("Spread Angle"), &mut settings.spread, 0.0..=180.0, 0);
    fields.choice(
        sheet,
        "rays.distribution",
        tr("Distribution"),
        &mut settings.distribution,
        &[(RayDistribution::Uniform, tr("Uniform")), (RayDistribution::Cosine, tr("Cosine"))],
    );
}

fn backface(sheet: &mut PropertySheet<'_>, settings: &mut BackfaceMode, fields: &mut BakeFields<'_>) {
    fields.choice(
        sheet,
        "ignore_backface",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Ignore Backface"),
        settings,
        &[(BackfaceMode::Never, tr("Never")), (BackfaceMode::Always, tr("Always")), (BackfaceMode::ByMeshName, tr("By Mesh Name"))],
    );
}

<<<<<<< HEAD
fn occlusion(ui: &mut Ui, edits: &mut Edits, label: &'static str, settings: &mut SelfOcclusion) {
    edits.choice(ui, label, settings, &[(SelfOcclusion::Always, tr("Always")), (SelfOcclusion::SameMeshName, tr("Only Same Mesh Name"))]);
}

fn ambient_occlusion(ui: &mut Ui, edits: &mut Edits, settings: &mut AmbientOcclusionSettings) {
    rays(ui, edits, &mut settings.rays);
    backface(ui, edits, &mut settings.ignore_backface);
    occlusion(ui, edits, tr("Self Occlusion"), &mut settings.self_occlusion);
    edits.choice(
        ui,
=======
fn occlusion(sheet: &mut PropertySheet<'_>, label: &str, settings: &mut SelfOcclusion, fields: &mut BakeFields<'_>, field: &str) {
    fields.choice(sheet, field, label, settings, &[(SelfOcclusion::Always, tr("Always")), (SelfOcclusion::SameMeshName, tr("Only Same Mesh Name"))]);
}

fn ambient_occlusion(sheet: &mut PropertySheet<'_>, settings: &mut AmbientOcclusionSettings, fields: &mut BakeFields<'_>) {
    rays(sheet, &mut settings.rays, fields);
    backface(sheet, &mut settings.ignore_backface, fields);
    occlusion(sheet, tr("Self Occlusion"), &mut settings.self_occlusion, fields, "self_occlusion");
    fields.choice(
        sheet,
        "attenuation",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Attenuation"),
        &mut settings.attenuation,
        &[
            (AmbientOcclusionAttenuation::None, tr("None")),
            (AmbientOcclusionAttenuation::Smooth, tr("Smooth")),
            (AmbientOcclusionAttenuation::Linear, tr("Linear")),
        ],
    );
<<<<<<< HEAD
    edits.check(ui, tr("Ground Plane"), &mut settings.ground_plane.enabled);
    let ground_plane = settings.ground_plane.enabled;
    edits.dependent(ui, ground_plane, tr("Ground plane settings"), |edits, ui| {
        edits.number(ui, tr("Ground Plane Offset"), &mut settings.ground_plane.offset, 0.0..=100.0, 2);
    });
}

fn curvature(ui: &mut Ui, edits: &mut Edits, settings: &mut CurvatureSettings) {
    edits.choice(
        ui,
=======
    fields.check(sheet, "ground_plane.enabled", tr("Ground Plane"), &mut settings.ground_plane.enabled);
    dependent(sheet, settings.ground_plane.enabled, |sheet| {
        fields.number(sheet, "ground_plane.offset", tr("Ground Plane Offset"), &mut settings.ground_plane.offset, 0.0..=100.0, 2);
    });
}

fn curvature(sheet: &mut PropertySheet<'_>, settings: &mut CurvatureSettings, fields: &mut BakeFields<'_>) {
    fields.choice(
        sheet,
        "method",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Method"),
        &mut settings.method,
        &[(CurvatureMethod::Mesh, tr("Generate from Mesh")), (CurvatureMethod::NormalMap, tr("Generate from Normal Map"))],
    );
    match settings.method {
        CurvatureMethod::NormalMap => {
<<<<<<< HEAD
            edits.number(ui, tr("Details"), &mut settings.normal_map.details, 0.0..=1.0, 2);
            edits.check(ui, tr("Enable Seams"), &mut settings.normal_map.enable_seams);
            let seams = settings.normal_map.enable_seams;
            edits.dependent(ui, seams, tr("Seam settings"), |edits, ui| {
                edits.number(ui, tr("Seams Intensity"), &mut settings.normal_map.seams_intensity, 0.0..=1.0, 2);
=======
            fields.number(sheet, "normal_map.details", tr("Details"), &mut settings.normal_map.details, 0.0..=1.0, 2);
            fields.check(sheet, "normal_map.enable_seams", tr("Enable Seams"), &mut settings.normal_map.enable_seams);
            let seams = settings.normal_map.enable_seams;
            dependent(sheet, seams, |sheet| {
                fields.number(sheet, "normal_map.seams_intensity", tr("Seams Intensity"), &mut settings.normal_map.seams_intensity, 0.0..=1.0, 2)
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
            });
        }
        CurvatureMethod::Mesh => {
            let mesh = &mut settings.mesh;
<<<<<<< HEAD
            edits.integer(ui, tr("Secondary Rays"), &mut mesh.rays, 1..=MAX_SECONDARY_RAYS);
            edits.number(ui, tr("Sampling Radius"), &mut mesh.sampling_radius, SHORTEST_DISTANCE..=if mesh.relative_to_bounding_box { 10.0 } else { 1.0 }, 5);
            if edits.check(ui, tr("Relative to Bounding Box"), &mut mesh.relative_to_bounding_box) && !mesh.relative_to_bounding_box {
                mesh.sampling_radius = mesh.sampling_radius.min(1.0);
            }
            occlusion(ui, edits, tr("Self Intersection"), &mut mesh.self_intersection);
            edits.check(ui, tr("Auto Tonemapping (per UV Tile)"), &mut mesh.auto_tonemapping);
            let manual_bounds = !mesh.auto_tonemapping;
            edits.dependent(ui, manual_bounds, tr("Value bounds"), |edits, ui| {
                edits.number(ui, tr("Value Bounds Min"), &mut mesh.value_min, -10.0..=10.0, 2);
                edits.number(ui, tr("Value Bounds Max"), &mut mesh.value_max, -10.0..=10.0, 2);
=======
            fields.integer(sheet, "mesh.rays", tr("Secondary Rays"), &mut mesh.rays, 1..=MAX_SECONDARY_RAYS);
            fields.number(
                sheet,
                "mesh.sampling_radius",
                tr("Sampling Radius"),
                &mut mesh.sampling_radius,
                SHORTEST_DISTANCE..=if mesh.relative_to_bounding_box { 10.0 } else { 1.0 },
                5,
            );
            if fields.check(sheet, "mesh.relative_to_bounding_box", tr("Relative to Bounding Box"), &mut mesh.relative_to_bounding_box)
                && !mesh.relative_to_bounding_box
                && !fields.edits_range()
            {
                mesh.sampling_radius = mesh.sampling_radius.min(1.0);
            }
            occlusion(sheet, tr("Self Intersection"), &mut mesh.self_intersection, fields, "mesh.self_intersection");
            fields.check(sheet, "mesh.auto_tonemapping", tr("Auto Tonemapping (per UV Tile)"), &mut mesh.auto_tonemapping);
            dependent(sheet, !mesh.auto_tonemapping, |sheet| {
                fields.number(sheet, "mesh.value_min", tr("Value Bounds Min"), &mut mesh.value_min, -10.0..=10.0, 2);
                fields.number(sheet, "mesh.value_max", tr("Value Bounds Max"), &mut mesh.value_max, -10.0..=10.0, 2);
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
            });
        }
    }
}

<<<<<<< HEAD
fn position(ui: &mut Ui, edits: &mut Edits, settings: &mut PositionSettings) {
    // Axis selection applies only in One Axis mode
    let mut one_axis = settings.axis != PositionAxis::All;
    edits.choice(ui, tr("Mode"), &mut one_axis, &[(false, tr("All Axis")), (true, tr("One Axis"))]);
    if one_axis && settings.axis == PositionAxis::All {
        settings.axis = PositionAxis::X;
    } else if !one_axis {
        settings.axis = PositionAxis::All;
    }
    edits.dependent(ui, one_axis, tr("Axis settings"), |edits, ui| {
        let mut axis = if one_axis { settings.axis } else { PositionAxis::X };
        edits.choice(ui, tr("Axis"), &mut axis, &[(PositionAxis::X, "X"), (PositionAxis::Y, "Y"), (PositionAxis::Z, "Z")]);
        if one_axis {
=======
fn position(sheet: &mut PropertySheet<'_>, settings: &mut PositionSettings, fields: &mut BakeFields<'_>) {
    // Axis selection applies only in One Axis mode
    let mut one_axis = settings.axis != PositionAxis::All;
    let all = json!(PositionAxis::All);
    let mixed_mode = fields.any_other("axis", |axis| (axis != &all) != one_axis);
    if choice(sheet, tr("Mode"), &mut one_axis, &[(false, tr("All Axis")), (true, tr("One Axis"))], mixed_mode) {
        fields.set_position_mode(one_axis);
    }
    dependent(sheet, one_axis, |sheet| {
        let mut axis = if settings.axis == PositionAxis::All { PositionAxis::X } else { settings.axis };
        let mixed_axis = fields.is_mixed("axis", axis);
        if choice(sheet, tr("Axis"), &mut axis, &[(PositionAxis::X, "X"), (PositionAxis::Y, "Y"), (PositionAxis::Z, "Z")], mixed_axis) {
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
            settings.axis = axis;
            fields.set("axis", axis);
        }
    });
<<<<<<< HEAD
    edits.choice(
        ui,
=======
    fields.choice(
        sheet,
        "normalization",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Normalization Type"),
        &mut settings.normalization,
        &[(PositionMode::BoundingBox, tr("BBox")), (PositionMode::BoundingSphere, tr("BSphere")), (PositionMode::None, tr("None"))],
    );
<<<<<<< HEAD
    edits.choice(
        ui,
=======
    fields.choice(
        sheet,
        "scale",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Normalization Scale"),
        &mut settings.scale,
        &[(PositionNormalizationScale::PerMaterial, tr("Per Material")), (PositionNormalizationScale::FullScene, tr("Full Scene"))],
    );
}

<<<<<<< HEAD
fn thickness(ui: &mut Ui, edits: &mut Edits, settings: &mut ThicknessSettings) {
    rays(ui, edits, &mut settings.rays);
    occlusion(ui, edits, tr("Self Occlusion"), &mut settings.self_occlusion);
    edits.choice(
        ui,
=======
fn thickness(sheet: &mut PropertySheet<'_>, settings: &mut ThicknessSettings, fields: &mut BakeFields<'_>) {
    rays(sheet, &mut settings.rays, fields);
    occlusion(sheet, tr("Self Occlusion"), &mut settings.self_occlusion, fields, "self_occlusion");
    fields.choice(
        sheet,
        "normalization",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Normalization"),
        &mut settings.normalization,
        &[
            (ThicknessNormalization::RelativeToRayDistances, tr("Relative to Ray Distances")),
            (ThicknessNormalization::RelativeToMinMax, tr("Relative to Min/Max (per UV Tile)")),
            (ThicknessNormalization::None, tr("None")),
        ],
    );
}

<<<<<<< HEAD
fn height(ui: &mut Ui, edits: &mut Edits, settings: &mut HeightSettings) {
    edits.choice(
        ui,
=======
fn height(sheet: &mut PropertySheet<'_>, settings: &mut HeightSettings, fields: &mut BakeFields<'_>) {
    fields.choice(
        sheet,
        "normalization",
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        tr("Normalization"),
        &mut settings.normalization,
        &[
            (HeightNormalization::RelativeToRayDistances, tr("Relative to Ray Distances")),
            (HeightNormalization::RelativeToLowMesh, tr("Relative to Low Mesh (per UV Tile)")),
            (HeightNormalization::RelativeToMinMax, tr("Relative to Min/Max (per UV Tile)")),
            (HeightNormalization::Manual, tr("Manual")),
        ],
    );
    let manual = settings.normalization == HeightNormalization::Manual;
<<<<<<< HEAD
    edits.dependent(ui, manual, tr("Manual scaling"), |edits, ui| {
        edits.number(ui, tr("Scaling Divisor"), &mut settings.scaling_divisor, SHORTEST_DISTANCE..=100.0, 5);
    });
}

fn bent_normal(ui: &mut Ui, edits: &mut Edits, settings: &mut BentNormalSettings) {
    rays(ui, edits, &mut settings.rays);
    backface(ui, edits, &mut settings.ignore_backface);
    occlusion(ui, edits, tr("Self Occlusion"), &mut settings.self_occlusion);
=======
    dependent(sheet, manual, |sheet| {
        fields.number(sheet, "scaling_divisor", tr("Scaling Divisor"), &mut settings.scaling_divisor, SHORTEST_DISTANCE..=100.0, 5)
    });
}

fn bent_normal(sheet: &mut PropertySheet<'_>, settings: &mut BentNormalSettings, fields: &mut BakeFields<'_>) {
    rays(sheet, &mut settings.rays, fields);
    backface(sheet, &mut settings.ignore_backface, fields);
    occlusion(sheet, tr("Self Occlusion"), &mut settings.self_occlusion, fields, "self_occlusion");
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}
