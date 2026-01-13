use il2cpp_resolver::Handle;
use tracing::{error, info};
use unity_libs::asset_bundle_module::AssetBundle;
use unity_libs::core_module::{Application, Material, Shader, Sprite};
use unity_libs::mscorlib::SystemType;
use unity_libs::text_rendering_module::Font;

const BUNDLE_NAME: &str = "ba-ex_resources.bundle";

static BUNDLE: Handle<AssetBundle> = Handle::new();
static BACKGROUND: Handle<Sprite> = Handle::new();
static MATERIAL: Handle<Material> = Handle::new();
static SHADER: Handle<Shader> = Handle::new();
static FONT: Handle<Font> = Handle::new();

pub fn init() -> bool {
    let path = get_bundle_path();
    info!("Loading asset bundle: {}", path);

    let bundle = match AssetBundle::load_from_file(&path) {
        Some(b) => b,
        None => {
            error!("Failed to load asset bundle at: {}", path);
            return false;
        }
    };

    let names = bundle.get_all_asset_names().to_vec();
    info!("Bundle contains {} assets", names.len());

    if let Some(sprite) = bundle
        .load_asset_internal("assets/ba-ex/background.png", SystemType::of::<Sprite>())
        .and_then(|o| Sprite::from_ptr(o.as_ptr()))
    {
        BACKGROUND.set(sprite);
        info!("Loaded background sprite");
    }

    if let Some(mat) = bundle
        .load_asset_internal("assets/ba-ex/uimaterial.mat", SystemType::of::<Material>())
        .and_then(|o| Material::from_ptr(o.as_ptr()))
    {
        MATERIAL.set(mat);
        info!("Loaded UI material");
    }

    if let Some(shader) = bundle
        .load_asset_internal("assets/ba-ex/uishader.shader", SystemType::of::<Shader>())
        .and_then(|o| Shader::from_ptr(o.as_ptr()))
    {
        SHADER.set(shader);
        info!("Loaded UI shader");
    }

    if let Some(font) = bundle
        .load_asset_internal(
            "assets/ba-ex/jetbrains_mono/jetbrainsmono-regular.ttf",
            SystemType::of::<Font>()
        )
        .and_then(|o| Font::from_ptr(o.as_ptr()))
    {
        FONT.set(font);
        info!("Loaded JetBrains Mono font");
    }

    BUNDLE.set(bundle);
    info!("Asset bundle loaded");
    true
}

pub fn shutdown() {
    if let Some(bundle) = BUNDLE.take() {
        bundle.unload(true);
        info!("Asset bundle unloaded");
    }
}

pub fn background() -> Option<Sprite> { BACKGROUND.get() }
pub fn material() -> Option<Material> { MATERIAL.get() }
pub fn font() -> Option<Font> { FONT.get() }

fn get_bundle_path() -> String {
    Application::get_data_path()
        .map(|p| p.to_string())
        .and_then(|s| {
            let path =
                std::path::PathBuf::from(&s).parent()?.join("BepInEx/plugins").join(BUNDLE_NAME);
            path.to_str().map(|s| s.replace('\\', "/"))
        })
        .unwrap_or_else(|| BUNDLE_NAME.to_string())
}
