//! Règle d'affichage des décorations de fenêtre (fenêtre principale et sous-fenêtres détachées).
//!
//! Par défaut (`masquer_par_defaut = false`), les barres de titre et boutons de fenêtre sont
//! toujours affichés. Lorsque l'utilisateur active le masquage dans les Paramètres, au moins un
//! déclencheur est obligatoirement actif parmi :
//! - la touche `Alt` (appui court = bascule verrouillée, maintien > 0,30 s = tant que tenue) ;
//! - la touche `AltGr` (même logique) ;
//! - le survol du bord supérieur de la fenêtre (hystérésis : apparition à y <= 14 px, maintien
//!   tant que le curseur reste dans la barre).

use crate::reglages::ReglagesDecorations;
use hote::Modificatrice;
use std::collections::HashMap;

/// Durée (secondes) à partir de laquelle un maintien seul montre les décorations tant que tenu.
pub const DELAI_MAINTIEN: f64 = 0.30;
/// Distance au bord supérieur (px) déclenchant l'apparition par survol.
pub const SEUIL_APPARITION_SURVOL: f32 = 14.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleMod {
    Alt,
    AltGr,
    Autre,
}

impl CleMod {
    pub fn depuis_hote(m: Modificatrice) -> Self {
        match m {
            Modificatrice::Alt => Self::Alt,
            Modificatrice::AltGr => Self::AltGr,
            _ => Self::Autre,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum EtatClavier {
    #[default]
    Repos,
    Tenue(CleMod, f64),
    Retenue(CleMod),
    Verrouillee,
}

#[derive(Clone, Debug)]
pub struct RegleDecorations {
    cfg: ReglagesDecorations,
    clavier: EtatClavier,
    survol_mere: bool,
    survol_filles: HashMap<String, bool>,
}

impl RegleDecorations {
    pub fn new(mut cfg: ReglagesDecorations) -> Self {
        cfg.garantir_declencheur();
        Self {
            cfg,
            clavier: EtatClavier::Repos,
            survol_mere: false,
            survol_filles: HashMap::new(),
        }
    }

    pub fn mettre_a_jour_config(&mut self, mut cfg: ReglagesDecorations) {
        cfg.garantir_declencheur();
        self.cfg = cfg;
        if !cfg.masquer_par_defaut {
            self.clavier = EtatClavier::Repos;
            self.survol_mere = false;
            self.survol_filles.clear();
        }
        if !cfg.reveil_survol_haut {
            self.survol_mere = false;
            self.survol_filles.clear();
        }
    }

    #[inline]
    pub fn est_masque_auto(&self) -> bool {
        self.cfg.masquer_par_defaut
    }

    fn prend(&self, c: CleMod) -> bool {
        match c {
            CleMod::Alt => self.cfg.reveil_alt,
            CleMod::AltGr => self.cfg.reveil_altgr,
            CleMod::Autre => false,
        }
    }

    /// Touche modificatrice enfoncée à l'instant `t` ; `seule` = aucune autre modificatrice tenue.
    pub fn appui(&mut self, c: CleMod, t: f64, seule: bool) {
        if !self.cfg.masquer_par_defaut {
            return;
        }
        let nous = self.prend(c);
        self.clavier = match self.clavier {
            EtatClavier::Repos if nous && seule => EtatClavier::Tenue(c, t),
            EtatClavier::Repos if nous => EtatClavier::Retenue(c),
            EtatClavier::Tenue(k, _) if c != k => EtatClavier::Retenue(k),
            EtatClavier::Verrouillee if nous => EtatClavier::Retenue(c),
            e => e,
        };
    }

    /// Touche modificatrice relâchée à l'instant `t`.
    pub fn relache(&mut self, c: CleMod, t: f64) {
        if !self.cfg.masquer_par_defaut {
            return;
        }
        self.clavier = match self.clavier {
            EtatClavier::Tenue(k, depuis) if k == c => {
                if t - depuis < DELAI_MAINTIEN {
                    EtatClavier::Verrouillee
                } else {
                    EtatClavier::Repos
                }
            }
            EtatClavier::Retenue(k) if k == c => EtatClavier::Repos,
            e => e,
        };
    }

    /// Une vraie touche (hors modificatrice seule) a été frappée.
    pub fn autre_touche(&mut self, alt_tenue: bool) {
        if !self.cfg.masquer_par_defaut {
            return;
        }
        self.clavier = match self.clavier {
            EtatClavier::Tenue(k, _) => EtatClavier::Retenue(k),
            EtatClavier::Verrouillee if alt_tenue => {
                if self.prend(CleMod::Alt) {
                    EtatClavier::Retenue(CleMod::Alt)
                } else {
                    EtatClavier::Repos
                }
            }
            EtatClavier::Repos if alt_tenue && self.prend(CleMod::Alt) => {
                EtatClavier::Retenue(CleMod::Alt)
            }
            e => e,
        };
    }

    /// Met à jour l'état de survol du bord supérieur de la fenêtre mère (`None` si le curseur sort).
    pub fn maj_survol_mere(&mut self, y: Option<f32>) {
        if !self.cfg.masquer_par_defaut || !self.cfg.reveil_survol_haut {
            self.survol_mere = false;
            return;
        }
        self.survol_mere = match y {
            Some(py) if self.survol_mere => py <= 40.0,
            Some(py) => py <= SEUIL_APPARITION_SURVOL,
            None => false,
        };
    }

    /// Met à jour l'état de survol du bord supérieur d'une sous-fenêtre détachée.
    pub fn maj_survol_fille(&mut self, id: &str, y: Option<f32>) {
        if !self.cfg.masquer_par_defaut || !self.cfg.reveil_survol_haut {
            self.survol_filles.remove(id);
            return;
        }
        let deja = self.survol_filles.get(id).copied().unwrap_or(false);
        let actif = match y {
            Some(py) if deja => py <= 34.0,
            Some(py) => py <= SEUIL_APPARITION_SURVOL,
            None => false,
        };
        if actif {
            self.survol_filles.insert(id.to_string(), true);
        } else {
            self.survol_filles.remove(id);
        }
    }

    /// Clic en dehors de la barre de décoration.
    pub fn clic_dehors(&mut self) {
        self.clavier = match self.clavier {
            EtatClavier::Tenue(k, _) => EtatClavier::Retenue(k),
            EtatClavier::Verrouillee => EtatClavier::Repos,
            e => e,
        };
    }

    /// Touche Échap : retourne `true` si la barre en surimpression était visible par clavier et la cache.
    pub fn echap(&mut self, t: f64) -> bool {
        if !self.cfg.masquer_par_defaut {
            return false;
        }
        let vues = self.clavier_visible(t);
        self.clic_dehors();
        vues
    }

    /// Cache immédiatement les décorations en surimpression (perte de focus, réduction…).
    pub fn cacher(&mut self) {
        self.clavier = EtatClavier::Repos;
        self.survol_mere = false;
        self.survol_filles.clear();
    }

    fn clavier_visible(&self, t: f64) -> bool {
        match self.clavier {
            EtatClavier::Verrouillee => true,
            EtatClavier::Tenue(_, depuis) => t - depuis >= DELAI_MAINTIEN,
            _ => false,
        }
    }

    /// Indique si la barre de la fenêtre mère doit être affichée à l'instant `t`.
    pub fn visible_mere(&self, t: f64) -> bool {
        !self.cfg.masquer_par_defaut
            || self.clavier_visible(t)
            || (self.cfg.reveil_survol_haut && self.survol_mere)
    }

    /// Indique si la barre d'une sous-fenêtre détachée doit être affichée à l'instant `t`.
    pub fn visible_fille(&self, id: &str, t: f64) -> bool {
        !self.cfg.masquer_par_defaut
            || self.clavier_visible(t)
            || (self.cfg.reveil_survol_haut && self.survol_filles.get(id).copied().unwrap_or(false))
    }

    /// Indique si un maintien clavier attend l'échéance de `DELAI_MAINTIEN`.
    pub fn en_attente(&self, t: f64) -> bool {
        self.cfg.masquer_par_defaut
            && matches!(self.clavier, EtatClavier::Tenue(_, depuis) if t - depuis < DELAI_MAINTIEN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reglages::DeclencheurDeco;

    #[test]
    fn par_defaut_les_decorations_sont_toujours_affichees() {
        let r = RegleDecorations::new(ReglagesDecorations::default());
        assert!(!r.est_masque_auto());
        assert!(r.visible_mere(0.0));
        assert!(r.visible_fille("visu", 0.0));
    }

    #[test]
    fn impossible_de_desactiver_le_dernier_declencheur_si_masque() {
        let mut cfg = ReglagesDecorations {
            masquer_par_defaut: true,
            reveil_alt: true,
            reveil_altgr: false,
            reveil_survol_haut: false,
        };
        assert!(!cfg.basculer_declencheur(DeclencheurDeco::Alt));
        assert!(cfg.reveil_alt);
        // En ajoutant le survol, on peut ensuite retirer Alt
        assert!(cfg.basculer_declencheur(DeclencheurDeco::SurvolHaut));
        assert!(cfg.basculer_declencheur(DeclencheurDeco::Alt));
        assert!(!cfg.reveil_alt && cfg.reveil_survol_haut);
    }

    #[test]
    fn survol_haut_et_clavier_fonctionnent_en_mode_masque() {
        let cfg = ReglagesDecorations {
            masquer_par_defaut: true,
            reveil_alt: true,
            reveil_altgr: true,
            reveil_survol_haut: true,
        };
        let mut r = RegleDecorations::new(cfg);
        assert!(!r.visible_mere(0.0));
        // Survol près du haut déclenche, puis reste visible jusqu'à y > 40
        r.maj_survol_mere(Some(8.0));
        assert!(r.visible_mere(0.1));
        r.maj_survol_mere(Some(30.0));
        assert!(r.visible_mere(0.2));
        r.maj_survol_mere(Some(60.0));
        assert!(!r.visible_mere(0.3));
        // Appui court sur AltGr verrouille, puis seconde pression cache
        r.appui(CleMod::AltGr, 1.0, true);
        r.relache(CleMod::AltGr, 1.12);
        assert!(r.visible_mere(1.2));
        assert!(r.visible_fille("fx", 1.2));
        r.appui(CleMod::Alt, 2.0, true);
        r.relache(CleMod::Alt, 2.1);
        assert!(!r.visible_mere(2.2));
    }
}
