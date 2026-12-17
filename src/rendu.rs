//! Démarrage graphique robuste de la fenêtre des réglages (wgpu).
//!
//! Sur certains postes (pilote graphique de base, machine virtuelle, bureau à
//! distance, carte ancienne), le choix automatique de wgpu échoue ou se bloque.
//! Ce module :
//! - choisit lui-même la carte graphique, compatible avec la fenêtre, en
//!   écartant les pilotes logiciels sauf en dernier recours ;
//! - demande au pilote des limites modestes, que toute carte accepte ;
//! - propose un mode « logiciel » (rendu par le processeur, WARP de Direct3D 12)
//!   utilisé automatiquement en second essai ;
//! - consigne dans le journal les cartes trouvées et les messages de wgpu.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui_wgpu::{self, WgpuSetup, WgpuSetupCreateNew};
use eframe::wgpu;

/// Mode de rendu de la fenêtre des réglages.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Carte graphique (Direct3D 12, Vulkan ou OpenGL), rendu logiciel en dernier recours.
    Normal,
    /// Rendu par le processeur en priorité (WARP), puis OpenGL.
    Logiciel,
}

/// Argument de ligne de commande qui impose le mode logiciel.
pub const ARG_LOGICIEL: &str = "--logiciel";

/// La première image de la fenêtre a-t-elle été dessinée ?
static PREMIERE_IMAGE: AtomicBool = AtomicBool::new(false);

pub fn premiere_image() -> bool {
    PREMIERE_IMAGE.load(Ordering::Relaxed)
}

pub fn marquer_premiere_image() {
    if !PREMIERE_IMAGE.swap(true, Ordering::Relaxed) {
        crate::journal::info("réglages : fenêtre affichée");
        #[cfg(windows)]
        crate::win::lanceur::signaler_affichage();
    }
}

fn rang_type(t: wgpu::DeviceType) -> u8 {
    match t {
        wgpu::DeviceType::DiscreteGpu => 0,
        wgpu::DeviceType::IntegratedGpu => 1,
        wgpu::DeviceType::VirtualGpu => 2,
        wgpu::DeviceType::Other => 3,
        wgpu::DeviceType::Cpu => 4,
    }
}

fn rang_backend(b: wgpu::Backend) -> u8 {
    match b {
        wgpu::Backend::Dx12 => 0,
        wgpu::Backend::Vulkan => 1,
        wgpu::Backend::Metal => 1,
        wgpu::Backend::Gl => 2,
        _ => 3,
    }
}

/// Clé de tri : plus petit = préféré.
fn rang(info: &wgpu::AdapterInfo, mode: Mode) -> (u8, u8) {
    let t = rang_type(info.device_type);
    match mode {
        Mode::Normal => (t, rang_backend(info.backend)),
        // Logiciel : WARP (processeur) d'abord, puis OpenGL, puis le reste.
        Mode::Logiciel => {
            let cpu = info.device_type == wgpu::DeviceType::Cpu;
            let gl = info.backend == wgpu::Backend::Gl;
            (
                if cpu {
                    0
                } else if gl {
                    1
                } else {
                    2
                },
                t,
            )
        }
    }
}

pub fn decrire(info: &wgpu::AdapterInfo) -> String {
    let pilote = if info.driver.is_empty() && info.driver_info.is_empty() {
        String::new()
    } else {
        format!(", pilote {} {}", info.driver, info.driver_info)
            .trim_end()
            .to_string()
    };
    format!(
        "{} [{:?}, {:?}{}]",
        info.name, info.backend, info.device_type, pilote
    )
}

/// Choisit la carte parmi celles qui savent dessiner dans la fenêtre.
fn choisir(
    adapters: &[wgpu::Adapter],
    surface: Option<&wgpu::Surface<'_>>,
    mode: Mode,
) -> Result<wgpu::Adapter, String> {
    if adapters.is_empty() {
        return Err(
            "aucune carte graphique utilisable (ni Direct3D 12, ni Vulkan, ni OpenGL 3.3)".into(),
        );
    }
    let mut candidats: Vec<(&wgpu::Adapter, wgpu::AdapterInfo)> = Vec::new();
    for a in adapters {
        let info = a.get_info();
        let compatible = surface.is_none_or(|s| a.is_surface_supported(s));
        crate::journal::info(&format!(
            "réglages : carte {}{}",
            decrire(&info),
            if compatible {
                ""
            } else {
                " - incompatible avec la fenêtre"
            }
        ));
        if compatible {
            candidats.push((a, info));
        }
    }
    candidats.sort_by_key(|(_, i)| rang(i, mode));
    match candidats.first() {
        Some((a, info)) => {
            crate::journal::info(&format!(
                "réglages : carte retenue ({mode:?}) : {}",
                decrire(info)
            ));
            Ok((*a).clone())
        }
        None => Err("aucune carte graphique ne peut dessiner dans la fenêtre".into()),
    }
}

/// Configuration wgpu adaptée au mode.
pub fn configuration(mode: Mode) -> egui_wgpu::WgpuConfiguration {
    let mut s = WgpuSetupCreateNew::without_display_handle();
    // WGPU_BACKEND reste prioritaire s'il est défini (dépannage avancé).
    if wgpu::Backends::from_env().is_none() {
        s.instance_descriptor.backends = match mode {
            // Sous Windows, Vulkan est écarté : certains pilotes Intel plantent dès son
            // initialisation, sans message. Direct3D 12 couvre toutes les cartes récentes.
            Mode::Normal if cfg!(windows) => wgpu::Backends::DX12 | wgpu::Backends::GL,
            Mode::Normal => wgpu::Backends::VULKAN | wgpu::Backends::GL | wgpu::Backends::METAL,
            Mode::Logiciel => wgpu::Backends::DX12 | wgpu::Backends::GL,
        };
    }
    s.power_preference = wgpu::PowerPreference::LowPower;
    s.native_adapter_selector = Some(Arc::new(move |adapters, surface| {
        choisir(adapters, surface, mode)
    }));
    s.device_descriptor = Arc::new(|adapter| {
        let disponibles = adapter.limits();
        let base = if adapter.get_info().backend == wgpu::Backend::Gl {
            wgpu::Limits::downlevel_webgl2_defaults()
        } else {
            wgpu::Limits::downlevel_defaults()
        };
        // Textures aussi grandes que la carte le permet (écrans 4K), sans dépasser 8192.
        let mut limites = base.using_resolution(disponibles.clone());
        limites.max_texture_dimension_2d = limites.max_texture_dimension_2d.min(8192);
        limites.max_texture_dimension_1d = limites.max_texture_dimension_1d.min(8192);
        wgpu::DeviceDescriptor {
            label: Some("VeilleCourrier"),
            required_limits: limites,
            ..Default::default()
        }
    });
    egui_wgpu::WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(s),
        ..Default::default()
    }
}

/// Liste toutes les cartes vues par wgpu (option --diagnostic).
pub fn inventaire() -> Vec<String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let cartes = futures::executor::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    cartes.iter().map(|a| decrire(&a.get_info())).collect()
}

/// Transmet au journal les messages de wgpu, egui et winit.
/// Avant l'affichage de la fenêtre : informations et avertissements ; ensuite : erreurs seulement.
struct Relais;

impl log::Log for Relais {
    fn enabled(&self, m: &log::Metadata) -> bool {
        if m.level() <= log::Level::Error {
            return true;
        }
        if premiere_image() {
            return false;
        }
        let t = m.target();
        let graphique = ["wgpu", "naga", "egui", "eframe", "winit"]
            .iter()
            .any(|p| t.starts_with(p));
        m.level() <= log::Level::Warn || (graphique && m.level() <= log::Level::Info)
    }

    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            crate::journal::ecrire(
                r.level().as_str(),
                &format!("{} : {}", r.target(), r.args()),
            );
        }
    }

    fn flush(&self) {}
}

static RELAIS: Relais = Relais;

pub fn installer_relais() {
    if log::set_logger(&RELAIS).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(nom: &str, t: wgpu::DeviceType, b: wgpu::Backend) -> wgpu::AdapterInfo {
        wgpu::AdapterInfo {
            name: nom.into(),
            ..wgpu::AdapterInfo::new(t, b)
        }
    }

    #[test]
    fn ordre_des_cartes() {
        let warp = info("WARP", wgpu::DeviceType::Cpu, wgpu::Backend::Dx12);
        let intel_gl = info("Intel", wgpu::DeviceType::IntegratedGpu, wgpu::Backend::Gl);
        let intel_dx = info(
            "Intel",
            wgpu::DeviceType::IntegratedGpu,
            wgpu::Backend::Dx12,
        );
        let nv_vk = info(
            "NVIDIA",
            wgpu::DeviceType::DiscreteGpu,
            wgpu::Backend::Vulkan,
        );
        let trier = |mode| {
            let mut v = [&warp, &intel_gl, &intel_dx, &nv_vk];
            v.sort_by_key(|i| rang(i, mode));
            v.iter()
                .map(|i| format!("{}/{:?}", i.name, i.backend))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            trier(Mode::Normal),
            ["NVIDIA/Vulkan", "Intel/Dx12", "Intel/Gl", "WARP/Dx12"]
        );
        assert_eq!(
            trier(Mode::Logiciel),
            ["WARP/Dx12", "Intel/Gl", "NVIDIA/Vulkan", "Intel/Dx12"]
        );
    }
}
