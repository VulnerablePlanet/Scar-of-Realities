//! Contorno geomÃƒÂ©trico en pantalla (S1B-05) con prepass de profundidad y normales.
//!
//! Lee las texturas del prepass y dibuja tinta donde hay discontinuidad de
//! profundidad relativa o de normal, en una cruz de 4 vecinos. Se compone en un
//! pase de postproceso propio, con `ViewTarget::post_process_write` (patrÃƒÂ³n del
//! ejemplo oficial `custom_post_processing` de Bevy 0.20).
//!
//! Coste separado: el prepass (DepthPrepass/NormalPrepass) y el filtro. La
//! comparaciÃƒÂ³n A/B con el contorno por material se hace en `style_spike`.

use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass, ViewPrepassTextures};
use bevy::core_pipeline::schedule::Core3d;
use bevy::core_pipeline::{Core3dSystems, FullscreenShader};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::prelude::*;
use bevy::render::extract_component::{
    ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
    UniformComponentPlugin,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    CachedRenderPipelineId, ColorTargetState, ColorWrites, FragmentState, Operations,
    PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor,
    Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages, ShaderType, TextureFormat,
    TextureSampleType, TextureView, TextureViewId,
    binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer},
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::ViewTarget;
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};

/// Shader del contorno (WESL).
pub const OUTLINE_SHADER_PATH: &str = "shaders/style_outline.wesl";

/// Ajustes del contorno, controlables desde el juego.
#[derive(Component, Default, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(bevy::render::RenderApp)]
pub struct OutlineSettings {
    /// Intensidad de la tinta (0 = desactivado).
    pub intensity: f32,
    /// Diferencia de profundidad relativa que se considera borde.
    pub depth_threshold: f32,
    /// Diferencia de normal (1 - dot) que se considera borde.
    pub normal_threshold: f32,
    /// Grosor del muestreo en pÃƒÂ­xeles.
    pub thickness: f32,
}

impl OutlineSettings {
    pub fn enabled() -> Self {
        Self {
            intensity: 1.0,
            depth_threshold: 0.08,
            normal_threshold: 0.35,
            thickness: 1.5,
        }
    }

    pub fn disabled() -> Self {
        Self {
            intensity: 0.0,
            ..Self::enabled()
        }
    }
}

/// Plugin del contorno geomÃƒÂ©trico.
pub struct ScreenOutlinePlugin;

impl Plugin for ScreenOutlinePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<OutlineSettings>::default(),
            UniformComponentPlugin::<OutlineSettings>::default(),
        ));

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, init_outline_pipeline)
            .add_systems(
                Render,
                prepare_outline_bind_groups.in_set(RenderSystems::PrepareBindGroups),
            )
            .add_systems(Core3d, outline_pass.in_set(Core3dSystems::PostProcess));
    }
}

/// Bind groups de las dos texturas de color del ViewTarget (ping-pong).
#[derive(Component)]
struct OutlineBindGroups {
    a: (TextureViewId, BindGroup),
    b: (TextureViewId, BindGroup),
}

#[derive(Resource)]
struct OutlinePipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    pipeline_id: CachedRenderPipelineId,
}

fn init_outline_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "outline_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                // Color de la escena (destino del postproceso).
                texture_2d(TextureSampleType::Float { filterable: true }),
                // Sampler del color.
                sampler(SamplerBindingType::Filtering),
                // Profundidad del prepass (no filtrar; multisampled por el MSAA de la cÃ¡mara).
                texture_depth_2d(),
                // Normales del prepass.
                texture_2d(TextureSampleType::Float { filterable: false }),
                // Ajustes del contorno.
                uniform_buffer::<OutlineSettings>(true),
            ),
        ),
    );
    let sampler = render_device.create_sampler(&SamplerDescriptor::default());
    let shader = asset_server.load(OUTLINE_SHADER_PATH);
    let vertex_state = fullscreen_shader.to_vertex_state();
    let pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("outline_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: vertex_state,
        fragment: Some(FragmentState {
            shader,
            targets: vec![Some(ColorTargetState {
                format: TextureFormat::Rgba8UnormSrgb,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(OutlinePipeline {
        layout,
        sampler,
        pipeline_id,
    });
}

fn prepare_outline_bind_groups(
    mut commands: Commands,
    mut views: Query<(
        Entity,
        &ViewTarget,
        &ViewPrepassTextures,
        Option<&mut OutlineBindGroups>,
    )>,
    pipeline: Option<Res<OutlinePipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<OutlineSettings>>,
    render_device: Res<RenderDevice>,
) {
    let Some(pipeline) = pipeline else {
        return;
    };
    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };
    let layout = pipeline_cache.get_bind_group_layout(&pipeline.layout);

    for (entity, view_target, prepass, mut maybe_bind_groups) in &mut views {
        let (Some(depth), Some(normal)) = (prepass.depth_only_view(), prepass.normal_view()) else {
            continue;
        };
        let create = |color: &TextureView| {
            (
                color.id(),
                render_device.create_bind_group(
                    "outline_bind_group",
                    &layout,
                    &BindGroupEntries::sequential((
                        color,
                        &pipeline.sampler,
                        depth,
                        normal,
                        settings_binding.clone(),
                    )),
                ),
            )
        };
        let main = view_target.main_texture_view();
        let other = view_target.main_texture_other_view();
        if let Some(bind_groups) = &mut maybe_bind_groups {
            if bind_groups.a.0 != main.id() {
                bind_groups.a = create(main);
            }
            if bind_groups.b.0 != other.id() {
                bind_groups.b = create(other);
            }
        } else {
            commands.entity(entity).insert(OutlineBindGroups {
                a: create(main),
                b: create(other),
            });
        }
    }
}

fn outline_pass(
    view: ViewQuery<(
        &ViewTarget,
        &DynamicUniformIndex<OutlineSettings>,
        &OutlineBindGroups,
    )>,
    pipeline: Option<Res<OutlinePipeline>>,
    pipeline_cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let Some(pipeline) = pipeline else {
        return;
    };
    let Some(render_pipeline) = pipeline_cache.get_render_pipeline(pipeline.pipeline_id) else {
        return;
    };
    let (view_target, settings_index, bind_groups) = view.into_inner();
    let post_process = view_target.post_process_write();
    let (_, bind_group) = if bind_groups.a.0 == post_process.source.id() {
        &bind_groups.a
    } else {
        &bind_groups.b
    };

    let mut render_pass = ctx
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("outline_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post_process.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    render_pass.set_pipeline(render_pipeline);
    render_pass.set_bind_group(0, bind_group, &[settings_index.index()]);
    render_pass.draw(0..3, 0..1);
}

/// AÃƒÂ±ade el prepass necesario a una cÃƒÂ¡mara y activa el contorno.
pub fn enable_outline_on_camera(
    commands: &mut Commands,
    camera: Entity,
    settings: OutlineSettings,
) {
    commands
        .entity(camera)
        .insert((DepthPrepass, NormalPrepass, settings));
}
