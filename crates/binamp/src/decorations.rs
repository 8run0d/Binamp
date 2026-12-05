//! Règle d'affichage des décorations de fenêtre à la touche Alt / AltGr.
//!
//! Par défaut, la fenêtre principale et les sous-fenêtres détachées n'affichent aucune
//! barre de titre ni bouton de fenêtre (réduire, agrandir, fermer). La touche configurée
//! (`Alt`, `AltGr`, ou les deux) les fait apparaître en surimpression :
//! - maintenue seule plus de `DELAI_MAINTIEN` (0,30 s) : visible tant qu'elle est tenue ;
//! - pressée puis relâchée seule avant ce délai : reste visible jusqu'à une seconde pression,
//!   `Échap` ou un clic hors de la barre de décoration ;
//! - une combinaison (`Alt+Tab`, `Ctrl+Alt`, `Alt+clic` hors barre) ne les montre pas.

use crate::reglages::ToucheDecorations;
use hote::Modificatrice;

/// Durée (secondes) à partir de laquelle un maintien seul montre les décorations tant que tenu.
pub const DELAI_MAINTIEN: f64 = 0.30;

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
enum Etat {
    #[default]
    Repos,
    Tenue(CleMod, f64),
    Retenue(CleMod),
    Verrouillee,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegleDecorations {
    touche: ToucheDecorations,
    etat: Etat,
}

impl RegleDecorations {
    pub fn new(touche: ToucheDecorations) -> Self {
        Self {
            touche,
            etat: Etat::Repos,
        }
    }

    pub fn definir_touche(&mut self, touche: ToucheDecorations) {
        self.touche = touche;
        self.etat = Etat::Repos;
    }

    fn prend(&self, c: CleMod) -> bool {
        matches!(
            (self.touche, c),
            (ToucheDecorations::Alt | ToucheDecorations::LesDeux, CleMod::Alt)
                | (ToucheDecorations::AltGr | ToucheDecorations::LesDeux, CleMod::AltGr)
        )
    }

    /// Touche modificatrice enfoncée à l'instant `t` ; `seule` = aucune autre modificatrice tenue.
    pub fn appui(&mut self, c: CleMod, t: f64, seule: bool) {
        let nous = self.prend(c);
        self.etat = match self.etat {
            Etat::Repos if nous && seule => Etat::Tenue(c, t),
            Etat::Repos if nous => Etat::Retenue(c),
            Etat::Tenue(k, _) if c != k => Etat::Retenue(k),
            Etat::Verrouillee if nous => Etat::Retenue(c),
            e => e,
        };
    }

    /// Touche modificatrice relâchée à l'instant `t`.
    pub fn relache(&mut self, c: CleMod, t: f64) {
        self.etat = match self.etat {
            Etat::Tenue(k, depuis) if k == c => {
                if t - depuis < DELAI_MAINTIEN {
                    Etat::Verrouillee
                } else {
                    Etat::Repos
                }
            }
            Etat::Retenue(k) if k == c => Etat::Repos,
            e => e,
        };
    }

    /// Une autre touche est frappée (combinaison).
    pub fn autre_touche(&mut self, alt_tenue: bool) {
        self.etat = match self.etat {
            Etat::Tenue(k, _) => Etat::Retenue(k),
            Etat::Verrouillee if alt_tenue => {
                if self.prend(CleMod::Alt) {
                    Etat::Retenue(CleMod::Alt)
                } else {
                    Etat::Repos
                }
            }
            Etat::Repos if alt_tenue && self.prend(CleMod::Alt) => Etat::Retenue(CleMod::Alt),
            e => e,
        };
    }

    /// Clic en dehors de la barre de décoration.
    pub fn clic_dehors(&mut self) {
        self.etat = match self.etat {
            Etat::Tenue(k, _) => Etat::Retenue(k),
            Etat::Verrouillee => Etat::Repos,
            e => e,
        };
    }

    /// Touche Échap : retourne `true` si les décorations étaient visibles (et les cache).
    pub fn echap(&mut self, t: f64) -> bool {
        let vues = self.visible(t);
        self.clic_dehors();
        vues
    }

    /// Cache immédiatement les décorations (perte de focus, réduction…).
    pub fn cacher(&mut self) {
        self.etat = Etat::Repos;
    }

    /// Bascule manuellement l'affichage verrouillé.
    #[allow(dead_code)]
    pub fn basculer(&mut self, t: f64) {
        if self.visible(t) {
            self.etat = Etat::Repos;
        } else {
            self.etat = Etat::Verrouillee;
        }
    }

    /// Les décorations doivent-elles être affichées à l'instant `t` ?
    pub fn visible(&self, t: f64) -> bool {
        match self.etat {
            Etat::Verrouillee => true,
            Etat::Tenue(_, depuis) => t - depuis >= DELAI_MAINTIEN,
            _ => false,
        }
    }

    /// Délai restant avant apparition si la touche est tenue seule avant `DELAI_MAINTIEN`.
    pub fn en_attente(&self, t: f64) -> bool {
        matches!(self.etat, Etat::Tenue(_, depuis) if t - depuis < DELAI_MAINTIEN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appui_court_verrouille_puis_seconde_pression_cache() {
        let mut r = RegleDecorations::new(ToucheDecorations::LesDeux);
        assert!(!r.visible(0.0));
        r.appui(CleMod::Alt, 1.0, true);
        assert!(!r.visible(1.1));
        r.relache(CleMod::Alt, 1.15);
        assert!(r.visible(1.2));
        // Seconde pression (AltGr fonctionne aussi en mode LesDeux)
        r.appui(CleMod::AltGr, 2.0, true);
        assert!(!r.visible(2.05));
        r.relache(CleMod::AltGr, 2.1);
        assert!(!r.visible(2.2));
    }

    #[test]
    fn maintien_long_affiche_puis_cache_au_relache() {
        let mut r = RegleDecorations::new(ToucheDecorations::AltGr);
        r.appui(CleMod::Alt, 0.0, true);
        assert!(!r.visible(0.5)); // Alt ignoré quand seul AltGr est choisi
        r.appui(CleMod::AltGr, 1.0, true);
        assert!(!r.visible(1.1));
        assert!(r.visible(1.35));
        r.relache(CleMod::AltGr, 1.5);
        assert!(!r.visible(1.6));
    }

    #[test]
    fn combinaison_alt_touche_ne_montre_pas_les_decorations() {
        let mut r = RegleDecorations::new(ToucheDecorations::LesDeux);
        r.appui(CleMod::Alt, 1.0, true);
        r.autre_touche(true);
        assert!(!r.visible(1.5));
        r.relache(CleMod::Alt, 1.6);
        assert!(!r.visible(1.7));
    }

    #[test]
    fn bascule_manuelle_affiche_et_cache() {
        let mut r = RegleDecorations::new(ToucheDecorations::LesDeux);
        assert!(!r.visible(0.0));
        r.basculer(0.5);
        assert!(r.visible(0.6));
        r.basculer(1.0);
        assert!(!r.visible(1.1));
    }
}
