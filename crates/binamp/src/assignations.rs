//! Raccourcis éditables unifiés (Clavier, Souris y compris boutons spéciaux & molette, MIDI)
//! et assignations de contrôles continus MIDI (Volume, Balance/Pan, Vitesse, Rack FX).

use crate::midi::{nom_note_midi, EvenementMidi};
use hote::{Bouton, Modificateurs, Nommee};
use serde::{Deserialize, Serialize};

/// Actions discrètes assignables à une touche clavier, un bouton de souris ou un message MIDI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionRaccourci {
    PlayPause,
    Stop,
    Suivant,
    Precedent,
    Avancer5s,
    Reculer5s,
    VolumePlus,
    VolumeMoins,
    Muet,
    VitessePlus,
    VitesseMoins,
    VitesseNormale,
    BasculerCurseurVitesse,
    Aleatoire,
    Repetition,
    ModeLeger,
    VisuSuivante,
    PaletteVisuSuivante,
    PleinEcranVisu,
    PanneauVisu,
    PanneauFx,
    PanneauPlaylist,
    PanneauParametres,
    BasculerEq,
    BasculerCompresseur,
    BasculerSpatial,
}

impl ActionRaccourci {
    pub const TOUTES: &[Self] = &[
        Self::PlayPause,
        Self::Stop,
        Self::Suivant,
        Self::Precedent,
        Self::Avancer5s,
        Self::Reculer5s,
        Self::VolumePlus,
        Self::VolumeMoins,
        Self::Muet,
        Self::VitessePlus,
        Self::VitesseMoins,
        Self::VitesseNormale,
        Self::BasculerCurseurVitesse,
        Self::Aleatoire,
        Self::Repetition,
        Self::ModeLeger,
        Self::VisuSuivante,
        Self::PaletteVisuSuivante,
        Self::PleinEcranVisu,
        Self::PanneauVisu,
        Self::PanneauFx,
        Self::PanneauPlaylist,
        Self::PanneauParametres,
        Self::BasculerEq,
        Self::BasculerCompresseur,
        Self::BasculerSpatial,
    ];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::PlayPause => "Lecture / Pause",
            Self::Stop => "Stop",
            Self::Suivant => "Piste suivante",
            Self::Precedent => "Piste précédente",
            Self::Avancer5s => "Avancer +5 s",
            Self::Reculer5s => "Reculer −5 s",
            Self::VolumePlus => "Volume +",
            Self::VolumeMoins => "Volume −",
            Self::Muet => "Muet",
            Self::VitessePlus => "Vitesse lecture +",
            Self::VitesseMoins => "Vitesse lecture −",
            Self::VitesseNormale => "Vitesse 1.0×",
            Self::BasculerCurseurVitesse => "Curseur vitesse",
            Self::Aleatoire => "Lecture aléatoire",
            Self::Repetition => "Répétition",
            Self::ModeLeger => "Mode réduit",
            Self::VisuSuivante => "Visualisation suivante",
            Self::PaletteVisuSuivante => "Palette visu suivante",
            Self::PleinEcranVisu => "Plein écran visu",
            Self::PanneauVisu => "Panneau Visualisation",
            Self::PanneauFx => "Panneau Rack FX",
            Self::PanneauPlaylist => "Panneau Playlist",
            Self::PanneauParametres => "Paramètres",
            Self::BasculerEq => "FX · Égaliseur ON/OFF",
            Self::BasculerCompresseur => "FX · Compresseur ON/OFF",
            Self::BasculerSpatial => "FX · Imagerie Stéréo ON/OFF",
        }
    }
}

/// Paramètres continus pilotables par un potard ou un fader MIDI (CC 0..127 ou PitchBend).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CibleContinueMidi {
    Volume,
    Balance,
    VitesseLecture,
    PositionPiste,
    EqPreampli,
    CompSeuil,
    CompRatio,
    CompAttaque,
    CompRelachement,
    CompGain,
    CompMix,
    SpatialLargeur,
    SpatialMonoGraves,
    SpatialEspace,
}

impl CibleContinueMidi {
    pub const TOUTES: &[Self] = &[
        Self::Volume,
        Self::Balance,
        Self::VitesseLecture,
        Self::PositionPiste,
        Self::EqPreampli,
        Self::CompSeuil,
        Self::CompRatio,
        Self::CompAttaque,
        Self::CompRelachement,
        Self::CompGain,
        Self::CompMix,
        Self::SpatialLargeur,
        Self::SpatialMonoGraves,
        Self::SpatialEspace,
    ];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::Volume => "Volume général",
            Self::Balance => "Balance (Pan)",
            Self::VitesseLecture => "Vitesse de lecture",
            Self::PositionPiste => "Position piste",
            Self::EqPreampli => "EQ · Préampli",
            Self::CompSeuil => "Compresseur · Seuil",
            Self::CompRatio => "Compresseur · Ratio",
            Self::CompAttaque => "Compresseur · Attaque",
            Self::CompRelachement => "Compresseur · Relâchement",
            Self::CompGain => "Compresseur · Gain",
            Self::CompMix => "Compresseur · Mix",
            Self::SpatialLargeur => "Stéréo · Largeur",
            Self::SpatialMonoGraves => "Stéréo · Mono Graves",
            Self::SpatialEspace => "Stéréo · Espace",
        }
    }
}

/// Boutons de souris assignables (y compris boutons latéraux MB4/MB5, boutons spéciaux et molette).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BoutonSourisAssign {
    Milieu,
    Arriere,
    Avant,
    Special(u16),
    MoletteHaut,
    MoletteBas,
    Gauche,
    Droit,
}

impl BoutonSourisAssign {
    pub fn depuis_hote(b: Bouton) -> Option<Self> {
        match b {
            Bouton::Gauche => Some(Self::Gauche),
            Bouton::Droit => Some(Self::Droit),
            Bouton::Milieu => Some(Self::Milieu),
            Bouton::Arriere => Some(Self::Arriere),
            Bouton::Avant => Some(Self::Avant),
            Bouton::Special(n) => Some(Self::Special(n)),
            Bouton::Autre => Some(Self::Special(8)),
        }
    }

    pub fn etiquette(self) -> String {
        match self {
            Self::Gauche => "Souris Gauche".into(),
            Self::Droit => "Souris Droit".into(),
            Self::Milieu => "Souris Milieu".into(),
            Self::Arriere => "Souris MB4".into(),
            Self::Avant => "Souris MB5".into(),
            Self::Special(n) => format!("Souris B{n}"),
            Self::MoletteHaut => "Molette Haut".into(),
            Self::MoletteBas => "Molette Bas".into(),
        }
    }
}

/// Déclencheur discret d'une action (clavier, souris/bouton spécial, ou message MIDI).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Declencheur {
    Clavier {
        touche: String,
        #[serde(default)]
        ctrl: bool,
        #[serde(default)]
        maj: bool,
        #[serde(default)]
        alt: bool,
    },
    Souris {
        bouton: BoutonSourisAssign,
        #[serde(default)]
        ctrl: bool,
        #[serde(default)]
        maj: bool,
        #[serde(default)]
        alt: bool,
    },
    MidiNote {
        canal: Option<u8>,
        note: u8,
    },
    MidiCcBouton {
        canal: Option<u8>,
        cc: u8,
    },
}

impl Declencheur {
    pub fn clavier(touche: &str) -> Self {
        Self::Clavier {
            touche: touche.to_string(),
            ctrl: false,
            maj: false,
            alt: false,
        }
    }

    pub fn clavier_mods(touche: &str, m: Modificateurs) -> Self {
        Self::Clavier {
            touche: touche.to_string(),
            ctrl: m.ctrl,
            maj: m.maj,
            alt: m.alt,
        }
    }

    pub fn souris(bouton: BoutonSourisAssign, m: Modificateurs) -> Self {
        Self::Souris {
            bouton,
            ctrl: m.ctrl,
            maj: m.maj,
            alt: m.alt,
        }
    }

    pub fn etiquette(&self) -> String {
        let mut p = String::new();
        match self {
            Self::Clavier {
                touche,
                ctrl,
                maj,
                alt,
            } => {
                if *ctrl {
                    p.push_str("Ctrl+");
                }
                if *alt {
                    p.push_str("Alt+");
                }
                if *maj {
                    p.push_str("Maj+");
                }
                p.push_str(match touche.as_str() {
                    " " => "Espace",
                    "Gauche" => "←",
                    "Droite" => "→",
                    "Haut" => "↑",
                    "Bas" => "↓",
                    "Retour" => "Retour",
                    "Suppr" => "Suppr",
                    "Entree" => "Entrée",
                    "PageHaut" => "Pg↑",
                    "PageBas" => "Pg↓",
                    "Debut" => "Début",
                    "Fin" => "Fin",
                    autre => autre,
                });
                p
            }
            Self::Souris {
                bouton,
                ctrl,
                maj,
                alt,
            } => {
                if *ctrl {
                    p.push_str("Ctrl+");
                }
                if *alt {
                    p.push_str("Alt+");
                }
                if *maj {
                    p.push_str("Maj+");
                }
                p.push_str(&bouton.etiquette());
                p
            }
            Self::MidiNote { canal, note } => match canal {
                Some(c) => format!("MIDI {} (ch {})", nom_note_midi(*note), c + 1),
                None => format!("MIDI {}", nom_note_midi(*note)),
            },
            Self::MidiCcBouton { canal, cc } => match canal {
                Some(c) => format!("MIDI CC {} (ch {})", cc, c + 1),
                None => format!("MIDI CC {}", cc),
            },
        }
    }

    pub fn correspond_midi(&self, ev: EvenementMidi) -> bool {
        match (self, ev) {
            (
                Self::MidiNote { canal, note },
                EvenementMidi::NoteOn {
                    canal: c,
                    note: n,
                    velocite,
                },
            ) => velocite > 0 && *note == n && canal.is_none_or(|ch| ch == c),
            (
                Self::MidiCcBouton { canal, cc },
                EvenementMidi::ControlChange {
                    canal: c,
                    cc: num,
                    valeur,
                },
            ) => valeur >= 64 && *cc == num && canal.is_none_or(|ch| ch == c),
            _ => false,
        }
    }
}

/// Source MIDI continue (Control Change 0..127 ou PitchBend).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SourceContinueMidi {
    Cc { canal: Option<u8>, cc: u8 },
    PitchBend { canal: Option<u8> },
}

impl SourceContinueMidi {
    pub fn etiquette(self) -> String {
        match self {
            Self::Cc { canal: Some(c), cc } => format!("CC {cc} (ch {})", c + 1),
            Self::Cc { canal: None, cc } => format!("CC {cc}"),
            Self::PitchBend { canal: Some(c) } => format!("PitchBend (ch {})", c + 1),
            Self::PitchBend { canal: None } => "PitchBend".into(),
        }
    }

    /// Retourne la valeur normalisée `0.0..=1.0` si l'événement MIDI correspond à cette source.
    pub fn valeur_norm(self, ev: EvenementMidi) -> Option<f32> {
        match (self, ev) {
            (
                Self::Cc { canal, cc },
                EvenementMidi::ControlChange {
                    canal: c,
                    cc: num,
                    valeur,
                },
            ) if cc == num && canal.is_none_or(|ch| ch == c) => {
                Some((valeur as f32 / 127.0).clamp(0.0, 1.0))
            }
            (Self::PitchBend { canal }, EvenementMidi::PitchBend { canal: c, valeur })
                if canal.is_none_or(|ch| ch == c) =>
            {
                Some(((valeur as f32 + 8192.0) / 16383.0).clamp(0.0, 1.0))
            }
            _ => None,
        }
    }
}

/// Convertit une touche nommée BVue en identifiant texte canonique.
pub fn canonique_nommee(n: Nommee) -> Option<&'static str> {
    Some(match n {
        Nommee::Entree => "Entree",
        Nommee::Retour => "Retour",
        Nommee::Suppr => "Suppr",
        Nommee::Gauche => "Gauche",
        Nommee::Droite => "Droite",
        Nommee::Haut => "Haut",
        Nommee::Bas => "Bas",
        Nommee::Debut => "Debut",
        Nommee::Fin => "Fin",
        Nommee::PageHaut => "PageHaut",
        Nommee::PageBas => "PageBas",
        Nommee::F1 => "F1",
        Nommee::F2 => "F2",
        Nommee::F3 => "F3",
        Nommee::F4 => "F4",
        Nommee::F5 => "F5",
        Nommee::F6 => "F6",
        Nommee::F7 => "F7",
        Nommee::F8 => "F8",
        Nommee::F9 => "F9",
        Nommee::F10 => "F10",
        Nommee::F11 => "F11",
        Nommee::F12 => "F12",
        Nommee::Inser => "Inser",
        Nommee::Espace => " ",
        Nommee::Echap | Nommee::Tab => return None,
    })
}

/// Normalise une chaîne de frappe clavier en identifiant canonique stable.
pub fn canonique_texte(s: &str) -> Option<String> {
    if s == " " {
        return Some(" ".into());
    }
    let ch = s.chars().next()?;
    if ch.is_control() {
        return None;
    }
    Some(ch.to_ascii_uppercase().to_string())
}

/// Table persistante de tous les raccourcis éditables (clavier, souris, MIDI) et contrôles continus MIDI.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableAssignations {
    pub raccourcis: Vec<(ActionRaccourci, Declencheur)>,
    #[serde(default)]
    pub controles_midi: Vec<(CibleContinueMidi, SourceContinueMidi)>,
}

impl Default for TableAssignations {
    fn default() -> Self {
        Self {
            raccourcis: vec![
                (ActionRaccourci::PlayPause, Declencheur::clavier(" ")),
                (ActionRaccourci::Suivant, Declencheur::clavier("N")),
                (ActionRaccourci::Precedent, Declencheur::clavier("P")),
                (
                    ActionRaccourci::Precedent,
                    Declencheur::Souris {
                        bouton: BoutonSourisAssign::Arriere,
                        ctrl: false,
                        maj: false,
                        alt: false,
                    },
                ),
                (
                    ActionRaccourci::Suivant,
                    Declencheur::Souris {
                        bouton: BoutonSourisAssign::Avant,
                        ctrl: false,
                        maj: false,
                        alt: false,
                    },
                ),
                (ActionRaccourci::Avancer5s, Declencheur::clavier("Droite")),
                (ActionRaccourci::Reculer5s, Declencheur::clavier("Gauche")),
                (ActionRaccourci::VolumePlus, Declencheur::clavier("Haut")),
                (ActionRaccourci::VolumeMoins, Declencheur::clavier("Bas")),
                (ActionRaccourci::Muet, Declencheur::clavier("M")),
                (ActionRaccourci::VitessePlus, Declencheur::clavier("]")),
                (ActionRaccourci::VitesseMoins, Declencheur::clavier("[")),
                (ActionRaccourci::VitesseNormale, Declencheur::clavier("Retour")),
                (
                    ActionRaccourci::BasculerCurseurVitesse,
                    Declencheur::clavier("W"),
                ),
                (ActionRaccourci::Aleatoire, Declencheur::clavier("S")),
                (ActionRaccourci::Repetition, Declencheur::clavier("R")),
                (ActionRaccourci::ModeLeger, Declencheur::clavier("L")),
                (ActionRaccourci::VisuSuivante, Declencheur::clavier("V")),
                (ActionRaccourci::PaletteVisuSuivante, Declencheur::clavier("C")),
                (ActionRaccourci::PleinEcranVisu, Declencheur::clavier("F")),
                (ActionRaccourci::PanneauVisu, Declencheur::clavier("1")),
                (ActionRaccourci::PanneauFx, Declencheur::clavier("2")),
                (ActionRaccourci::PanneauPlaylist, Declencheur::clavier("3")),
                (ActionRaccourci::PanneauParametres, Declencheur::clavier("4")),
                (ActionRaccourci::BasculerEq, Declencheur::clavier("E")),
                (ActionRaccourci::BasculerCompresseur, Declencheur::clavier("K")),
                (ActionRaccourci::BasculerSpatial, Declencheur::clavier("G")),
            ],
            controles_midi: Vec::new(),
        }
    }
}

impl TableAssignations {
    pub fn declencheurs_pour(&self, action: ActionRaccourci) -> Vec<&Declencheur> {
        self.raccourcis
            .iter()
            .filter_map(|(a, d)| (*a == action).then_some(d))
            .collect()
    }

    pub fn resume_action(&self, action: ActionRaccourci) -> String {
        let liste = self.declencheurs_pour(action);
        if liste.is_empty() {
            "—".into()
        } else {
            liste
                .into_iter()
                .map(|d| d.etiquette())
                .collect::<Vec<_>>()
                .join("  /  ")
        }
    }

    pub fn source_continue_pour(&self, cible: CibleContinueMidi) -> Option<SourceContinueMidi> {
        self.controles_midi
            .iter()
            .find_map(|(c, s)| (*c == cible).then_some(*s))
    }

    /// Assigne un déclencheur à `action` (retire un doublon éventuel ailleurs ; garde un
    /// éventuel déclencheur d'une autre modalité comme Souris + Clavier sur la même action).
    pub fn assigner_action(&mut self, action: ActionRaccourci, decl: Declencheur) {
        // Retire ce déclencheur précis s'il était déjà pris par une autre action
        self.raccourcis.retain(|(_, d)| d != &decl);
        // Remplace le déclencheur de même famille (clavier / souris / midi) sur cette action
        let meme_famille = |a: &Declencheur, b: &Declencheur| {
            matches!(
                (a, b),
                (Declencheur::Clavier { .. }, Declencheur::Clavier { .. })
                    | (Declencheur::Souris { .. }, Declencheur::Souris { .. })
                    | (
                        Declencheur::MidiNote { .. } | Declencheur::MidiCcBouton { .. },
                        Declencheur::MidiNote { .. } | Declencheur::MidiCcBouton { .. }
                    )
            )
        };
        self.raccourcis
            .retain(|(a, d)| !(*a == action && meme_famille(d, &decl)));
        self.raccourcis.push((action, decl));
    }

    pub fn effacer_action(&mut self, action: ActionRaccourci) {
        self.raccourcis.retain(|(a, _)| *a != action);
    }

    pub fn assigner_continu(&mut self, cible: CibleContinueMidi, src: SourceContinueMidi) {
        self.controles_midi.retain(|(c, _)| *c != cible);
        self.controles_midi.push((cible, src));
    }

    pub fn effacer_continu(&mut self, cible: CibleContinueMidi) {
        self.controles_midi.retain(|(c, _)| *c != cible);
    }

    pub fn trouver_clavier(&self, touche: &str, m: Modificateurs) -> Option<ActionRaccourci> {
        self.raccourcis.iter().find_map(|(a, d)| match d {
            Declencheur::Clavier {
                touche: t,
                ctrl,
                maj,
                alt,
            } if t == touche && *ctrl == m.ctrl && *maj == m.maj && *alt == m.alt => Some(*a),
            _ => None,
        })
    }

    pub fn trouver_souris(
        &self,
        bouton: BoutonSourisAssign,
        m: Modificateurs,
    ) -> Option<ActionRaccourci> {
        self.raccourcis.iter().find_map(|(a, d)| match d {
            Declencheur::Souris {
                bouton: b,
                ctrl,
                maj,
                alt,
            } if *b == bouton && *ctrl == m.ctrl && *maj == m.maj && *alt == m.alt => Some(*a),
            _ => None,
        })
    }

    pub fn trouver_midi(&self, ev: EvenementMidi) -> Option<ActionRaccourci> {
        self.raccourcis
            .iter()
            .find_map(|(a, d)| d.correspond_midi(ev).then_some(*a))
    }

    pub fn cibles_continues(&self, ev: EvenementMidi) -> Vec<(CibleContinueMidi, f32)> {
        self.controles_midi
            .iter()
            .filter_map(|(c, s)| s.valeur_norm(ev).map(|v| (*c, v)))
            .collect()
    }
}

/// Cible actuellement en attente d'apprentissage (*Learn*) dans l'onglet Contrôles & MIDI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CibleApprentissage {
    Action(ActionRaccourci),
    ContinuMidi(CibleContinueMidi),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assignations_clavier_souris_et_midi_fonctionnent() {
        let mut t = TableAssignations::default();
        assert_eq!(
            t.trouver_clavier("W", Modificateurs::default()),
            Some(ActionRaccourci::BasculerCurseurVitesse)
        );
        assert_eq!(
            t.trouver_souris(BoutonSourisAssign::Arriere, Modificateurs::default()),
            Some(ActionRaccourci::Precedent)
        );

        // Réassignation d'un bouton spécial de souris + MIDI CC continu sur le volume
        t.assigner_action(
            ActionRaccourci::PlayPause,
            Declencheur::souris(BoutonSourisAssign::Special(9), Modificateurs::default()),
        );
        assert_eq!(
            t.trouver_souris(BoutonSourisAssign::Special(9), Modificateurs::default()),
            Some(ActionRaccourci::PlayPause)
        );
        // La touche Espace sur PlayPause reste préservée (autre modalité)
        assert_eq!(
            t.trouver_clavier(" ", Modificateurs::default()),
            Some(ActionRaccourci::PlayPause)
        );

        t.assigner_continu(
            CibleContinueMidi::Volume,
            SourceContinueMidi::Cc {
                canal: Some(0),
                cc: 7,
            },
        );
        let res = t.cibles_continues(EvenementMidi::ControlChange {
            canal: 0,
            cc: 7,
            valeur: 127,
        });
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].0, CibleContinueMidi::Volume);
        assert!((res[0].1 - 1.0).abs() < 1e-4);
    }

    #[test]
    fn nommee_espace_et_touches_fonction_f1_f12_reconnues() {
        let mut t = TableAssignations::default();
        assert_eq!(canonique_nommee(Nommee::Espace), Some(" "));
        assert_eq!(
            t.trouver_clavier(canonique_nommee(Nommee::Espace).unwrap(), Modificateurs::default()),
            Some(ActionRaccourci::PlayPause)
        );
        let touches_f = [
            (Nommee::F1, "F1"),
            (Nommee::F2, "F2"),
            (Nommee::F3, "F3"),
            (Nommee::F4, "F4"),
            (Nommee::F5, "F5"),
            (Nommee::F6, "F6"),
            (Nommee::F7, "F7"),
            (Nommee::F8, "F8"),
            (Nommee::F9, "F9"),
            (Nommee::F10, "F10"),
            (Nommee::F11, "F11"),
            (Nommee::F12, "F12"),
            (Nommee::Inser, "Inser"),
        ];
        for (touche, attendu) in touches_f {
            assert_eq!(canonique_nommee(touche), Some(attendu));
        }
        // Assignation et résolution d'une touche de fonction sur une action multimédia
        let decl_f8 = Declencheur::clavier("F8");
        assert_eq!(decl_f8.etiquette(), "F8");
        t.assigner_action(ActionRaccourci::Suivant, decl_f8);
        assert_eq!(
            t.trouver_clavier(canonique_nommee(Nommee::F8).unwrap(), Modificateurs::default()),
            Some(ActionRaccourci::Suivant)
        );
    }
}
