//! Visualisation « Décibel 2D » : spectre fréquentiel symétrique en fines barres
//! (graves au centre, aigus vers les deux bords formant naturellement une pyramide),
//! avec dérive centrifuge fluide depuis le milieu vers la gauche et la droite,
//! micro-carrés scintillants légèrement glitchés au sommet, rideau vertical strié
//! et verrous de suivi `TRACKED` glissant vers l'extérieur.

use crate::dessin::{cadre, ligne, rect, texte, texte_droite, Zone};
use crate::theme::{BudgetGraphique, ThemeBinamp};
use crate::visu::palette::CouleursVisu;
use binamp_audio::{TrameAnalyse, NB_BANDES, NB_BINS_SPECTRO};
use toile::{Couleur, Image, Toile};

/// Nombre de fines barres par demi-côté (symétrique gauche / droite depuis le centre).
const DEMI_BARRES: usize = 96;
/// Vitesse constante de dérive centrifuge depuis le centre (barres par seconde), indépendante de la musique.
const VITESSE_DERIVE: f32 = 10.5;
/// Cadence du micro-scintillement / glitch des carrés de crête (Hz).
const FREQ_SCINTILLEMENT: f32 = 18.0;

#[derive(Clone, Copy, Debug)]
struct CibleSuivie {
    /// Côté : `-1.0` (dérive vers la gauche) ou `+1.0` (dérive vers la droite).
    cote: f32,
    /// Distance normalisée depuis le centre (`0.0..=1.0`), croît doucement en s'écartant du milieu.
    rayon: f32,
    /// Horodatage capturé à la naissance de la cible.
    temps_naissance: f32,
    /// Niveau lissé suivi en dB.
    db_lisse: f32,
}

/// État persistant de la visualisation « Décibel 2D ».
pub struct EtatDecibel {
    /// Spectre haute résolution lissé (index 0 = graves au centre, 127 = aigus aux bords).
    spectre_g: [f32; NB_BINS_SPECTRO],
    spectre_d: [f32; NB_BINS_SPECTRO],
    /// Crêtes rapides pour les aiguilles et carrés scintillants.
    cretes_g: [f32; NB_BINS_SPECTRO],
    cretes_d: [f32; NB_BINS_SPECTRO],
    /// Phase continue de dérive centrifuge `[0.0, 1.0)` (mouvement au sous-pixel vers les 2 bords).
    phase_derive: f32,
    /// Compteur entier de traits émis depuis le centre (identifiant stable qui glisse avec chaque barre).
    compteur_emission: u64,
    /// Horloge continue (secondes) et tick discret du scintillement glitch.
    horloge_sec: f32,
    tick_glitch: u64,
    accum_glitch: f32,
    niveau_lisse: f32,
    crete_globale: f32,
    cibles: Vec<CibleSuivie>,
    prochain_cote: f32,
}

impl Default for EtatDecibel {
    fn default() -> Self {
        Self {
            spectre_g: [0.0; NB_BINS_SPECTRO],
            spectre_d: [0.0; NB_BINS_SPECTRO],
            cretes_g: [0.0; NB_BINS_SPECTRO],
            cretes_d: [0.0; NB_BINS_SPECTRO],
            phase_derive: 0.0,
            compteur_emission: 1024,
            horloge_sec: 0.0,
            tick_glitch: 0,
            accum_glitch: 0.0,
            niveau_lisse: 0.0,
            crete_globale: 0.02,
            cibles: vec![
                CibleSuivie {
                    cote: -1.0,
                    rayon: 0.24,
                    temps_naissance: 0.8,
                    db_lisse: -12.0,
                },
                CibleSuivie {
                    cote: 1.0,
                    rayon: 0.56,
                    temps_naissance: 1.6,
                    db_lisse: -16.5,
                },
            ],
            prochain_cote: 1.0,
        }
    }
}

#[inline]
fn hash_u64(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^= x >> 33;
    x
}

#[inline]
fn alea_unitaire(a: u64, b: u64) -> f32 {
    let h = hash_u64(a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_add(0x517C_C1B7));
    ((h >> 40) as f32) / ((1u64 << 24) as f32)
}

impl EtatDecibel {
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt = dt.clamp(0.001, 0.05);
        self.horloge_sec += dt;

        // 1. Dérive centrifuge douce et constante depuis le milieu vers les 2 bords
        // (totalement indépendante de la vitesse ou du volume de la musique)
        self.phase_derive += dt * VITESSE_DERIVE;
        while self.phase_derive >= 1.0 {
            self.phase_derive -= 1.0;
            self.compteur_emission = self.compteur_emission.wrapping_add(1);
        }

        // 2. Horloge discrète de scintillement / micro-glitch des carrés de crête
        self.accum_glitch += dt * FREQ_SCINTILLEMENT;
        while self.accum_glitch >= 1.0 {
            self.accum_glitch -= 1.0;
            self.tick_glitch = self.tick_glitch.wrapping_add(1);
        }

        // 3. Mise à jour temps réel du spectre fréquentiel (graves index 0 -> aigus index 127)
        let k_monte = 1.0 - (-dt * 34.0).exp();
        let k_descend = 1.0 - (-dt * 9.5).exp();
        let k_crete_desc = 1.0 - (-dt * 3.8).exp();

        // Légère différenciation stéréo L/R à partir des niveaux RMS G/D pour garder une vie organique
        let bal_g = (0.86 + 0.28 * trame.rms_g / (trame.rms_g + trame.rms_d + 0.02)).clamp(0.78, 1.18);
        let bal_d = (0.86 + 0.28 * trame.rms_d / (trame.rms_g + trame.rms_d + 0.02)).clamp(0.78, 1.18);

        let mut max_courant = 0.0_f32;
        for i in 0..NB_BINS_SPECTRO {
            let b_idx = (i * NB_BANDES / NB_BINS_SPECTRO).min(NB_BANDES - 1);
            let spec = trame.colonne_spectro[i];
            let bande = trame.bandes[b_idx];
            // Combinaison fine (colonne 128 bins) + densité musicale (64 bandes log)
            let brut = (0.62 * spec + 0.38 * bande).clamp(0.0, 1.0);

            // Micro-variation harmonique L/R sur les bins voisins pour éviter une symétrie mécanique figée
            let voisin_g = trame.colonne_spectro[i.saturating_sub(1)];
            let voisin_d = trame.colonne_spectro[(i + 1).min(NB_BINS_SPECTRO - 1)];
            let cible_g = ((brut * 0.84 + voisin_g * 0.16) * bal_g).clamp(0.0, 1.0);
            let cible_d = ((brut * 0.84 + voisin_d * 0.16) * bal_d).clamp(0.0, 1.0);

            let cg = if cible_g > self.spectre_g[i] { k_monte } else { k_descend };
            let cd = if cible_d > self.spectre_d[i] { k_monte } else { k_descend };
            self.spectre_g[i] += (cible_g - self.spectre_g[i]) * cg;
            self.spectre_d[i] += (cible_d - self.spectre_d[i]) * cd;

            if self.spectre_g[i] >= self.cretes_g[i] {
                self.cretes_g[i] = self.spectre_g[i];
            } else {
                self.cretes_g[i] += (self.spectre_g[i] - self.cretes_g[i]) * k_crete_desc;
            }
            if self.spectre_d[i] >= self.cretes_d[i] {
                self.cretes_d[i] = self.spectre_d[i];
            } else {
                self.cretes_d[i] += (self.spectre_d[i] - self.cretes_d[i]) * k_crete_desc;
            }

            max_courant = max_courant.max(self.spectre_g[i]).max(self.spectre_d[i]);
        }

        let rms = 0.5 * (trame.rms_g + trame.rms_d);
        let niv = (0.60 * max_courant + 0.40 * rms).clamp(0.0, 1.0);
        let k_niv = if niv > self.niveau_lisse { k_monte } else { k_descend };
        self.niveau_lisse += (niv - self.niveau_lisse) * k_niv;
        self.crete_globale = (self.crete_globale * (1.0 - dt * 0.40)).max(self.niveau_lisse);

        // 4. Faire dériver les cibles verrouillées depuis le centre vers les 2 bords au même rythme
        let v_rayon = VITESSE_DERIVE / DEMI_BARRES as f32;
        let mut cibles = std::mem::take(&mut self.cibles);
        for c in &mut cibles {
            c.rayon += dt * v_rayon;
            let amp = self.echantillonner_spectre(c.rayon, c.cote < 0.0).0;
            let db = (20.0 * amp.max(0.004).log10()).clamp(-48.0, 0.0);
            c.db_lisse += (db - c.db_lisse) * (1.0 - (-dt * 12.0).exp());
        }
        cibles.retain(|c| c.rayon <= 0.94);
        self.cibles = cibles;

        // Réémettre une nouvelle cible près du centre quand une ancienne sort du cadre
        let peut_emettre = self.cibles.len() < 3
            && self.cibles.iter().all(|c| c.rayon > 0.24)
            && self.niveau_lisse > 0.08;
        if peut_emettre {
            let cote = self.prochain_cote;
            self.prochain_cote = -self.prochain_cote;
            let r_init = 0.06 + 0.08 * alea_unitaire(self.compteur_emission, self.tick_glitch);
            let amp = self.echantillonner_spectre(r_init, cote < 0.0).0;
            let db = (20.0 * amp.max(0.004).log10()).clamp(-48.0, 0.0);
            self.cibles.push(CibleSuivie {
                cote,
                rayon: r_init,
                temps_naissance: self.horloge_sec,
                db_lisse: db,
            });
        }
    }

    /// Lit `(amplitude, crete)` pour une distance normalisée `r` depuis le centre (`0.0` = graves,
    /// `1.0` = aigus), avec interpolation douce entre bins spectraux.
    #[inline]
    fn echantillonner_spectre(&self, r: f32, gauche: bool) -> (f32, f32) {
        let r = r.clamp(0.0, 1.0);
        // Échelle perceptuelle : plus de résolution sur les graves/médiums au cœur de la pyramide
        let pos = r.powf(1.22) * (NB_BINS_SPECTRO - 1) as f32;
        let i0 = (pos.floor() as usize).min(NB_BINS_SPECTRO - 1);
        let i1 = (i0 + 1).min(NB_BINS_SPECTRO - 1);
        let frac = pos - pos.floor();

        let (sp, cr) = if gauche {
            (&self.spectre_g, &self.cretes_g)
        } else {
            (&self.spectre_d, &self.cretes_d)
        };
        let amp_brute = sp[i0] + (sp[i1] - sp[i0]) * frac;
        let cr_brute = cr[i0] + (cr[i1] - cr[i0]) * frac;

        // Profil pyramidal naturel : les graves au centre dominent, les aigus aux bords restent vifs mais plus bas,
        // avec compression douce en haut (soft-knee) pour éviter tout plateau écrasé sur les fortes basses.
        let profil_pyramide = 0.22 + 0.78 * (1.0 - r).powf(1.42);
        let brut_amp = amp_brute.powf(0.92) * profil_pyramide * 1.08;
        let brut_cr = cr_brute.powf(0.92) * profil_pyramide * 1.08;
        let compresser = |v: f32| -> f32 {
            if v <= 0.72 {
                v.max(0.0)
            } else {
                0.72 + 0.26 * ((v - 0.72) / 0.38).tanh()
            }
        };
        (compresser(brut_amp), compresser(brut_cr))
    }
}

fn formater_horodatage(sec: f32) -> String {
    let s_tot = sec.max(0.0);
    let mins = (s_tot / 60.0).floor() as u32;
    let reste = s_tot - mins as f32 * 60.0;
    format!("{:02}:{:05.2}", mins % 100, reste)
}

/// Peint la visualisation « Décibel 2D » (adaptée nativement au thème sombre ET au thème clair).
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    _trame: &TrameAnalyse,
    etat: &EtatDecibel,
    densite: f32,
) {
    if z.l < 40.0 || z.h < 40.0 {
        return;
    }

    rect(img, rep, z, c.fond);

    let clair = c.clair;
    let haute_densite = theme.budget != BudgetGraphique::Sobre;
    let pas_k = if haute_densite { 1usize } else { 2usize };

    let y_plafond = z.y + (z.h * 0.19).clamp(24.0, 56.0);
    let y_sol = z.bas();
    let h_utile = (y_sol - y_plafond).max(32.0);
    let x_centre = z.x + z.l * 0.5;
    let demi_l = z.l * 0.5;
    let pas_col = demi_l / DEMI_BARRES as f32;
    let w_col = (pas_col * pas_k as f32).max(1.1);

    let col_rideau_base = if clair {
        Couleur([78, 80, 86, 255])
    } else {
        Couleur([156, 162, 174, 255])
    };
    let col_fibre = c.secondaire;
    let col_bloc = c.crete;
    let col_accent_pic = c.primaire;
    let col_grille_fine = if clair {
        Couleur([62, 66, 74, 34])
    } else {
        Couleur([210, 216, 228, 24])
    };
    let col_texte_tel = if clair {
        Couleur([42, 46, 54, 185])
    } else {
        Couleur([205, 210, 220, 170])
    };

    // 1. Repères horizontaux dB discrets + axe gauche + ligne plafond PK 0.0 dB
    ligne(img, rep, z.x, y_plafond, z.droite(), y_plafond, col_grille_fine, 1.0);
    let graduations = [
        (0.16_f32, "-6"),
        (0.36, "-12"),
        (0.52, "-18"),
        (0.64, "-24"),
        (0.76, "-36"),
    ];
    let x_axe = z.x + 8.0;
    ligne(img, rep, x_axe, y_plafond, x_axe, z.y + z.h * 0.80, col_grille_fine, 1.0);
    for (part, lbl) in graduations {
        let gy = y_plafond + h_utile * part;
        ligne(img, rep, x_axe, gy, x_axe + 5.0, gy, col_texte_tel.alpha(0.55), 1.0);
        if z.l >= 280.0 && z.h >= 120.0 {
            texte(
                toile,
                img,
                rep,
                lbl,
                &theme.police_mono,
                7.5,
                500.0,
                x_axe + 8.0,
                gy - 4.5,
                col_texte_tel.alpha(0.75),
                densite,
            );
        }
    }

    // 2. Fines barres fréquentielles symétriques dérivant depuis le milieu vers la gauche et la droite
    let mut sommets_g: Vec<(f32, f32, f32)> = Vec::with_capacity(DEMI_BARRES / pas_k + 2);
    let mut sommets_d: Vec<(f32, f32, f32)> = Vec::with_capacity(DEMI_BARRES / pas_k + 2);
    let mut pic_max: Option<(f32, f32)> = None;

    for cote_gauche in [true, false] {
        let signe = if cote_gauche { -1.0_f32 } else { 1.0_f32 };
        let sel_cote = if cote_gauche { 0xA11Cu64 } else { 0xD33Fu64 };

        let mut k = 0usize;
        while k <= DEMI_BARRES {
            // Position centrifuge au sous-pixel : la barre k=0 naît directement sur l'axe central
            // (zéro fente noire au milieu) puis glisse continûment vers le bord.
            let dist_barres = (k as f32 + etat.phase_derive - 1.0).max(0.0);
            let r = (dist_barres / DEMI_BARRES as f32).clamp(0.0, 1.0);
            let x = x_centre + signe * dist_barres * pas_col;
            let w_eff = if k == 0 {
                (etat.phase_derive * pas_col * pas_k as f32).max(1.0)
            } else {
                w_col
            };
            if x < z.x - w_col || x > z.droite() + w_col {
                k += pas_k;
                continue;
            }

            // Identifiant stable de cette barre qui voyage avec elle depuis sa naissance au centre
            let id_barre = etat.compteur_emission.wrapping_sub(k as u64);
            let strie = 0.25 + 0.75 * alea_unitaire(id_barre, sel_cote);
            let grain_glitch = alea_unitaire(id_barre ^ sel_cote, etat.tick_glitch);
            let grain_glitch_2 = alea_unitaire(id_barre.wrapping_mul(3), etat.tick_glitch.wrapping_add(7));

            // Vraie énergie fréquentielle de la musique à cette position radiale
            let (amp, crete) = etat.echantillonner_spectre(r, cote_gauche);
            // Légère modulation striée par barre pour donner du grain vertical vivant
            let mod_barre = 0.84 + 0.30 * strie;
            // Petit scintillement glitch rapide sur la hauteur (plus nerveux quand la musique joue)
            let jitter_h = if amp > 0.04 {
                (grain_glitch - 0.5) * 0.075 * (0.35 + 0.65 * amp)
            } else {
                0.0
            };

            let socle = 0.12 + 0.08 * (1.0 - r);
            let h_norm = (socle + (amp * mod_barre + jitter_h).max(0.0) * 0.84).clamp(0.10, 0.985);
            let y_crete = y_sol - h_norm * h_utile;
            let h_tot = (y_sol - y_crete).max(4.0);

            // Fondu doux tout au bord de l'écran
            let fondu_bord = ((1.0 - r) * 8.0).clamp(0.15, 1.0);
            let bx = if cote_gauche { x - w_eff } else { x };
            let intensite = (0.32 + 0.68 * strie) * (0.45 + 0.55 * (1.0 - r * 0.65)) * fondu_bord;

            // a) Rideau vertical fin jusqu'en bas (stries qui glissent vers l'extérieur)
            let a_voile = (0.07 + 0.16 * intensite).clamp(0.05, 0.25);
            rect(
                img,
                rep,
                Zone::new(bx, y_crete, w_eff + 0.3, h_tot),
                col_rideau_base.alpha(a_voile),
            );

            // b) Fibre intermédiaire de hauteur organique
            let h_mid = (h_tot * (0.26 + 0.36 * strie)).clamp(8.0, h_tot);
            let a_mid = (0.09 + 0.24 * intensite * (0.35 + 0.65 * amp)).clamp(0.07, 0.38);
            rect(
                img,
                rep,
                Zone::new(bx, y_crete, (w_eff * 0.85).max(1.0), h_mid),
                col_fibre.alpha(a_mid),
            );

            // c) Tige lumineuse fine sous le sommet de la barre
            let h_tige = (h_tot * (0.10 + 0.18 * amp)).clamp(4.0, 48.0);
            let a_tige = (0.22 + 0.52 * amp * fondu_bord).clamp(0.16, 0.78);
            rect(
                img,
                rep,
                Zone::new(bx, y_crete, (w_eff * 0.58).max(1.0), h_tige),
                if amp > 0.44 { col_bloc } else { col_fibre }.alpha(a_tige),
            );

            // d) Fine aiguille verticale sur les pics tendus (monte vers le plafond)
            if crete > 0.30 && grain_glitch > 0.26 {
                let l_aig = ((crete - 0.24) * h_utile * 0.42 * (0.65 + 0.65 * grain_glitch_2))
                    .min(y_crete - y_plafond);
                if l_aig > 5.0 {
                    let ax = bx + w_eff * 0.45;
                    ligne(
                        img,
                        rep,
                        ax,
                        y_crete,
                        ax,
                        (y_crete - l_aig).max(y_plafond),
                        col_bloc.alpha((0.24 + 0.48 * crete * fondu_bord).clamp(0.18, 0.78)),
                        0.75,
                    );
                }
            }

            // e) Petit carré / micro-bloc scintillant légèrement glitché au sommet de la barre
            let seuil_apparition = if amp > 0.18 { 0.18 } else { 0.42 };
            if grain_glitch > seuil_apparition {
                let cote_carre = (w_col * 1.15).clamp(2.4, 4.2);
                let bh = (cote_carre * (0.85 + 1.15 * grain_glitch_2 * (0.4 + 0.6 * amp)))
                    .clamp(2.4, 7.2);
                // Petit décrochage vertical glitché (-3.5..+3.5 px)
                let dy_glitch = (grain_glitch_2 - 0.5) * 6.5 * (0.3 + 0.7 * amp);
                let y_carre = (y_crete - bh * 0.45 + dy_glitch).clamp(y_plafond, y_sol - bh);
                // Scintillement net de luminosité
                let scint = (0.52 + 0.48 * grain_glitch).clamp(0.45, 1.0) * fondu_bord;
                let col_cap = if amp > 0.56 && grain_glitch_2 > 0.72 {
                    col_accent_pic
                } else {
                    col_bloc
                };
                rect(
                    img,
                    rep,
                    Zone::new(bx - 0.2, y_carre, cote_carre, bh),
                    col_cap.alpha(scint),
                );

                // Second micro-carré décroché en écho glitch sur les barres riches
                if haute_densite && amp > 0.26 && grain_glitch > 0.74 {
                    let decal_sec = if grain_glitch_2 > 0.5 {
                        -(4.0 + 10.0 * grain_glitch_2)
                    } else {
                        5.0 + 14.0 * grain_glitch_2
                    };
                    let y_sec = (y_crete + decal_sec).clamp(y_plafond + 1.0, y_sol - 3.0);
                    rect(
                        img,
                        rep,
                        Zone::new(bx, y_sec, (cote_carre * 0.85).max(2.0), (cote_carre * 0.85).max(2.0)),
                        col_bloc.alpha((0.45 + 0.40 * grain_glitch_2) * fondu_bord),
                    );
                }
            }

            let sx = bx + w_eff * 0.5;
            if pic_max.is_none_or(|(_, py)| y_crete < py) {
                pic_max = Some((sx, y_crete));
            }
            if cote_gauche {
                sommets_g.push((sx, y_crete, amp));
            } else {
                sommets_d.push((sx, y_crete, amp));
            }

            k += pas_k;
        }
    }

    // 3. Fins filaments sismiques courants sur les deux flancs de la pyramide
    let col_fil = col_bloc.alpha(if clair { 0.38 } else { 0.30 });
    for serie in [&sommets_g, &sommets_d] {
        let mut prec: Option<(f32, f32)> = None;
        for (idx, &(sx, sy, amp)) in serie.iter().enumerate() {
            let ond = ((idx as f32 * 0.7 + etat.horloge_sec * 3.0).sin() * 0.5 + 0.5) * (6.0 + 14.0 * amp);
            let yf = (sy + ond).min(y_sol - 2.0);
            if let Some((px, py)) = prec {
                ligne(img, rep, px, py, sx, yf, col_fil, 0.7);
            }
            prec = Some((sx, yf));
        }
    }

    // 4. Verrous de suivi glissants (dérivent depuis le centre vers leur côté gauche/droite)
    if z.l >= 240.0 && z.h >= 110.0 {
        for cible in &etat.cibles {
            let vx = x_centre + cible.cote * cible.rayon * demi_l;
            if vx < z.x + 36.0 || vx > z.droite() - 46.0 {
                continue;
            }
            let (amp, _) = etat.echantillonner_spectre(cible.rayon, cible.cote < 0.0);
            let socle = 0.12 + 0.08 * (1.0 - cible.rayon);
            let h_norm = (socle + amp * 0.86).clamp(0.12, 0.96);
            let vy = y_sol - h_norm * h_utile;
            let cy = (vy + 10.0).clamp(y_plafond + 16.0, y_sol - 22.0);

            let cote = 18.0_f32;
            let zc = Zone::new(vx - cote * 0.5, cy - cote * 0.5, cote, cote);

            ligne(img, rep, vx, y_plafond, vx, y_sol, col_grille_fine, 0.7);
            ligne(img, rep, z.x, cy, z.droite(), cy, col_grille_fine.alpha(0.55), 0.6);

            cadre(img, rep, zc, Couleur::TRANSPARENT, col_bloc.alpha(0.72), 1.0);
            ligne(img, rep, vx - 2.5, cy, vx + 2.5, cy, col_accent_pic, 1.0);
            ligne(img, rep, vx, cy - 2.5, vx, cy + 2.5, col_accent_pic, 1.0);

            let lbl_t = formater_horodatage(cible.temps_naissance);
            let lbl_db = format!("{:.1} dB", cible.db_lisse);
            let tx = (zc.x - 2.0).clamp(z.x + 28.0, z.droite() - 56.0);
            let ty = (zc.y - 22.0).max(y_plafond + 2.0);
            texte(
                toile,
                img,
                rep,
                &lbl_t,
                &theme.police_mono,
                7.5,
                700.0,
                tx,
                ty,
                col_bloc.alpha(0.88),
                densite,
            );
            texte(
                toile,
                img,
                rep,
                &lbl_db,
                &theme.police_mono,
                7.0,
                500.0,
                tx,
                ty + 9.0,
                col_texte_tel,
                densite,
            );
        }

        // 5. Télémétrie périphérique (axe central NOW, dB·CENTRE, PK et triangle sommet)
        ligne(img, rep, x_centre, z.y + 18.0, x_centre, y_sol, col_grille_fine, 0.75);

        let db_centre = (20.0 * etat.niveau_lisse.max(0.004).log10()).clamp(-48.0, 0.0);
        texte(
            toile,
            img,
            rep,
            &format!("NOW {}", formater_horodatage(etat.horloge_sec)),
            &theme.police_mono,
            8.0,
            700.0,
            x_centre - 34.0,
            z.y + 4.0,
            col_bloc.alpha(0.82),
            densite,
        );
        texte(
            toile,
            img,
            rep,
            &format!("{:.1} dB", db_centre),
            &theme.police_mono,
            7.5,
            500.0,
            x_centre - 18.0,
            z.y + 14.0,
            col_texte_tel,
            densite,
        );

        if let Some((px, _)) = pic_max {
            let ty = y_plafond - 1.0;
            img.polygone(
                rep,
                &[
                    [px - 3.5, ty - 5.0, 0.0],
                    [px + 3.5, ty - 5.0, 0.0],
                    [px, ty, 0.0],
                ],
                col_accent_pic,
            );
        }

        texte(
            toile,
            img,
            rep,
            "dB · CENTRE",
            &theme.police_mono,
            7.5,
            600.0,
            x_axe,
            y_plafond - 13.0,
            col_texte_tel,
            densite,
        );
        let pk_db = (20.0 * etat.crete_globale.max(0.004).log10()).clamp(-48.0, 0.0);
        texte_droite(
            toile,
            img,
            rep,
            &format!("PK {:.1} dB", pk_db),
            &theme.police_mono,
            7.5,
            600.0,
            Zone::new(z.x, y_plafond - 14.0, z.l, 12.0),
            10.0,
            col_texte_tel,
            densite,
        );

        if z.h >= 160.0 {
            let y_tel = z.bas() - 44.0;
            texte_droite(
                toile,
                img,
                rep,
                &format!(
                    "SIG {:>5.1} dB  ·  {:02} TRACKED",
                    db_centre,
                    etat.cibles.len()
                ),
                &theme.police_mono,
                7.5,
                500.0,
                Zone::new(z.x, y_tel, z.l, 12.0),
                10.0,
                col_texte_tel.alpha(0.75),
                densite,
            );
        }
    }
}
