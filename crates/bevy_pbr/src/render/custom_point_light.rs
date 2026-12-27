use bevy_app::{App, Plugin};
use bevy_asset::{Assets, Handle};
use bevy_ecs::prelude::*;
use bevy_render::{
    extract_component::{ExtractComponent, ExtractComponentPlugin},
    render_resource::Buffer,
    RenderApp,
};
use bevy_shader::Shader;

/// Opt a point light into the application's PBR lighting module.
/// Other lights retain the standard response. Clustering, shadow maps and
/// visibility are identical to ordinary point lights in both modes.
#[derive(Component, Clone, Copy, Debug, ExtractComponent, PartialEq, Eq)]
#[extract_app(RenderApp)]
pub enum CustomPointLight {
    /// Customize distance attenuation and the diffuse cosine. The renderer
    /// still evaluates the material's BRDF, textures and cast shadows.
    Direct,
    /// Skip direct and transmitted light. Evaluate after the standard direct
    /// and indirect contributions, with access to the light's shadow map.
    Indirect,
}

/// Optional GPU data shared by the application's custom point lights.
///
/// Insert in the render world before [`crate::init_mesh_pipeline_view_layouts`].
/// The view layout retains this storage buffer and exposes it to the fragment
/// shader as `mesh_view_bindings::custom_point_light_data`, an array of floats.
/// The application owns the indexing, capacity and any GPU work to populate
/// it before shading. Omit the resource to leave the view layout unchanged.
#[derive(Resource, Clone)]
pub struct CustomPointLightBuffer(pub Buffer);

/// Registers application-defined point light shading for forward and deferred
/// PBR. Add after the renderer. Only lights with [`CustomPointLight`] opt in.
///
/// The WESL module must define these functions (types from `bevy_pbr::render`).
/// Each light ID indexes `mesh_view_bindings::clustered_lights.data`.
///
/// ```text
/// fn distance_attenuation(id: u32, distance_squared: f32, range_falloff: f32) -> f32
/// fn diffuse_cosine(id: u32, unclamped_cosine: f32) -> f32
/// struct DirectSamples { /* application fields */ }
/// fn record_direct_sample(id: u32, surface: pbr_types::PbrInput,
///     shadow: f32, samples: ptr<function, DirectSamples>)
/// fn indirect_point_light(id: u32, surface: pbr_types::PbrInput,
///     cluster: clustered_forward::ClusterableObjectIndexRanges, samples: DirectSamples,
///     diffuse: vec3<f32>, F0: vec3<f32>, direct: vec3<f32>, indirect: vec3<f32>) -> vec3<f32>
/// ```
///
/// The first function returns the full distance attenuation, including the
/// supplied smooth range cutoff. Each surface starts with zero-initialized
/// `DirectSamples`. For every marked direct light, `record_direct_sample`
/// receives the shadow map visibility before material and contact shading.
/// Visibility is one if the light has no map or the mesh opts out of shadows.
/// The last function returns the updated indirect light
/// before exposure. It runs once per indirect point light in the cluster and
/// must account for distance, range, and occlusion.
pub struct CustomPointLightPlugin {
    /// Source of the `bevy_pbr::render::custom_point_light` module.
    pub shader: &'static str,
}

#[derive(Resource)]
pub(crate) struct CustomPointLightShader {
    _handle: Handle<Shader>,
}

impl Plugin for CustomPointLightPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ExtractComponentPlugin::<CustomPointLight>::default());
        let shader = Shader::from_wesl(
            self.shader,
            "embedded://bevy_pbr/render/custom_point_light.wesl",
        );
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(shader);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.insert_resource(CustomPointLightShader { _handle: handle });
        }
    }
}
