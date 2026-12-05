//! Contrôle multimédia système MPRIS2 (D-Bus) pour KDE, Hyprland et les touches clavier/casque.

use binamp_audio::EtatLecture;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
#[cfg(target_os = "linux")]
use std::collections::HashMap;
#[cfg(target_os = "linux")]
use std::thread;
#[cfg(target_os = "linux")]
use zbus::zvariant::Value;
#[cfg(target_os = "linux")]
use zbus::{connection::Builder, interface};

#[derive(Clone, Debug)]
pub enum CommandeMpris {
    Lire,
    Pause,
    PlayPause,
    Stop,
    Suivant,
    Precedent,
    AllerA(f64),
    Volume(f64),
}

#[derive(Clone, Debug, Default)]
pub struct EtatMpris {
    pub etat: String,
    pub titre: String,
    pub artiste: String,
    pub album: String,
    pub duree_us: i64,
    pub position_us: i64,
    pub volume: f64,
}

impl EtatMpris {
    pub fn depuis(
        etat: EtatLecture,
        titre: &str,
        artiste: &str,
        album: &str,
        duree_sec: f64,
        position_sec: f64,
        volume: f32,
    ) -> Self {
        Self {
            etat: match etat {
                EtatLecture::EnLecture => "Playing".into(),
                EtatLecture::EnPause => "Paused".into(),
                EtatLecture::Arrete => "Stopped".into(),
            },
            titre: titre.to_string(),
            artiste: artiste.to_string(),
            album: album.to_string(),
            duree_us: (duree_sec.max(0.0) * 1_000_000.0) as i64,
            position_us: (position_sec.max(0.0) * 1_000_000.0) as i64,
            volume: volume as f64,
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;

    struct RacineMpris;

    #[interface(name = "org.mpris.MediaPlayer2")]
    impl RacineMpris {
    fn raise(&self) {}
    fn quit(&self) {}

    #[zbus(property)]
    fn can_quit(&self) -> bool {
        false
    }
    #[zbus(property)]
    fn can_raise(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn has_track_list(&self) -> bool {
        false
    }
    #[zbus(property)]
    fn identity(&self) -> &str {
        "Binamp"
    }
    #[zbus(property)]
    fn desktop_entry(&self) -> &str {
        "binamp"
    }
    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> {
        vec!["file".into()]
    }
    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<String> {
        vec![
            "audio/flac".into(),
            "audio/mpeg".into(),
            "audio/ogg".into(),
            "audio/opus".into(),
            "audio/wav".into(),
            "audio/mp4".into(),
        ]
    }
}

struct LecteurMpris {
    etat: Arc<Mutex<EtatMpris>>,
    envoi: Sender<CommandeMpris>,
    reveil: Arc<dyn Fn() + Send + Sync>,
}

impl LecteurMpris {
    fn envoyer(&self, cmd: CommandeMpris) {
        let _ = self.envoi.send(cmd);
        (self.reveil)();
    }
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl LecteurMpris {
    fn next(&self) {
        self.envoyer(CommandeMpris::Suivant);
    }
    fn previous(&self) {
        self.envoyer(CommandeMpris::Precedent);
    }
    fn pause(&self) {
        self.envoyer(CommandeMpris::Pause);
    }
    fn play_pause(&self) {
        self.envoyer(CommandeMpris::PlayPause);
    }
    fn stop(&self) {
        self.envoyer(CommandeMpris::Stop);
    }
    fn play(&self) {
        self.envoyer(CommandeMpris::Lire);
    }
    fn seek(&self, offset_us: i64) {
        let pos = self
            .etat
            .lock()
            .map(|e| (e.position_us + offset_us).max(0) as f64 / 1_000_000.0)
            .unwrap_or(0.0);
        self.envoyer(CommandeMpris::AllerA(pos));
    }

    #[zbus(property)]
    fn playback_status(&self) -> String {
        self.etat
            .lock()
            .map(|e| e.etat.clone())
            .unwrap_or_else(|_| "Stopped".into())
    }

    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, Value<'static>> {
        let e = self.etat.lock().map(|g| g.clone()).unwrap_or_default();
        let mut m: HashMap<String, Value<'static>> = HashMap::new();
        m.insert(
            "mpris:trackid".into(),
            Value::from("/org/mpris/MediaPlayer2/binamp/piste"),
        );
        m.insert("mpris:length".into(), Value::from(e.duree_us));
        if !e.titre.is_empty() {
            m.insert("xesam:title".into(), Value::from(e.titre));
        }
        if !e.artiste.is_empty() {
            m.insert("xesam:artist".into(), Value::from(vec![e.artiste]));
        }
        if !e.album.is_empty() {
            m.insert("xesam:album".into(), Value::from(e.album));
        }
        m
    }

    #[zbus(property)]
    fn volume(&self) -> f64 {
        self.etat.lock().map(|e| e.volume).unwrap_or(0.8)
    }

    #[zbus(property)]
    fn set_volume(&self, v: f64) {
        self.envoyer(CommandeMpris::Volume(v.clamp(0.0, 1.5)));
    }

    #[zbus(property)]
    fn position(&self) -> i64 {
        self.etat.lock().map(|e| e.position_us).unwrap_or(0)
    }

    #[zbus(property)]
    fn rate(&self) -> f64 {
        1.0
    }
    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        1.0
    }
    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        1.0
    }
    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn can_play(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn can_pause(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn can_seek(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn can_control(&self) -> bool {
        true
    }
}

    pub fn demarrer_mpris(
        etat: Arc<Mutex<EtatMpris>>,
        envoi: Sender<CommandeMpris>,
        reveil: Arc<dyn Fn() + Send + Sync>,
    ) {
        let _ = thread::Builder::new().name("binamp-mpris".into()).spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            rt.block_on(async move {
                let lecteur = LecteurMpris {
                    etat,
                    envoi,
                    reveil,
                };
                let _conn = match Builder::session()
                    .and_then(|b| b.name("org.mpris.MediaPlayer2.binamp"))
                    .and_then(|b| b.serve_at("/org/mpris/MediaPlayer2", RacineMpris))
                    .and_then(|b| b.serve_at("/org/mpris/MediaPlayer2", lecteur))
                {
                    Ok(b) => match b.build().await {
                        Ok(c) => c,
                        Err(_) => return,
                    },
                    Err(_) => return,
                };
                std::future::pending::<()>().await;
            });
        });
    }
}

/// Lance le service MPRIS2 en arrière-plan sous Linux (sans effet hors Linux).
pub fn demarrer_mpris(
    etat: Arc<Mutex<EtatMpris>>,
    envoi: Sender<CommandeMpris>,
    reveil: Arc<dyn Fn() + Send + Sync>,
) {
    #[cfg(target_os = "linux")]
    linux::demarrer_mpris(etat, envoi, reveil);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (etat, envoi, reveil);
    }
}
