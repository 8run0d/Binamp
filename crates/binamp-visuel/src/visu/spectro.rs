//! Spectrogramme glissant GPU (texture circulaire 320 × 128 RGBA8), piloté par `PaletteVisu`.

use crate::dessin::{ligne, texte, Zone};
use crate::theme::{BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_BINS_SPECTRO};
use toile::{Couleur, FormatTexture, Image, Texture, Toile, Vignette};

pub struct SpectrogrammeGpu {
    largeur: u32,
    hauteur: u32,
    texture: Option<Texture>,
    colonne_courante: u32,
    derniere_sequence: u64,
    dernier_clair: Option<bool>,
    derniere_palette: Option<PaletteVisu>,
    tampon_colonne: Vec<u8>,
}

impl SpectrogrammeGpu {
    pub fn nouveau() -> Self {
        let largeur = 320;
        let hauteur = NB_BINS_SPECTRO as u32;
        Self {
            largeur,
            hauteur,
            texture: None,
            colonne_courante: 0,
            derniere_sequence: 0,
            dernier_clair: None,
            derniere_palette: None,
            tampon_colonne: vec![0; (hauteur as usize) * 4],
        }
    }

    /// Oublie le handle de texture GPU périmé après reconstruction du contexte graphique.
    pub fn oublier_gpu(&mut self) {
        self.texture = None;
        self.colonne_courante = 0;
        self.derniere_sequence = 0;
    }

    /// Indique si la texture GPU du spectrogramme est actuellement allouée.
    pub fn a_texture_gpu(&self) -> bool {
        self.texture.is_some()
    }

    pub fn alimenter(&mut self, toile: &mut Toile, c: &CouleursVisu, trame: &TrameAnalyse) {
        let besoin_raz = self.texture.is_none()
            || self.dernier_clair != Some(c.clair)
            || self.derniere_palette != Some(c.palette);
        if besoin_raz {
            let t = match self.texture {
                Some(t) => t,
                None => {
                    let t = toile.creer_texture(self.largeur, self.hauteur, FormatTexture::Couleur, false);
                    self.texture = Some(t);
                    t
                }
            };
            let nb_pixels = (self.largeur * self.hauteur) as usize;
            let mut fond = Vec::with_capacity(nb_pixels * 4);
            let rgba = c.fond.0;
            for _ in 0..nb_pixels {
                fond.extend_from_slice(&rgba);
            }
            toile.ecrire_texture(t, [0, 0, self.largeur, self.hauteur], &fond);
            self.colonne_courante = 0;
            self.derniere_sequence = 0;
            self.dernier_clair = Some(c.clair);
            self.derniere_palette = Some(c.palette);
        }
        if trame.sequence == self.derniere_sequence {
            return;
        }
        self.derniere_sequence = trame.sequence;

        for y in 0..self.hauteur as usize {
            let bin = (NB_BINS_SPECTRO - 1).saturating_sub(y);
            let rgba = c.rampe(trame.colonne_spectro[bin].powf(1.35)).0;
            let o = y * 4;
            self.tampon_colonne[o..o + 4].copy_from_slice(&rgba);
        }
        if let Some(t) = self.texture {
            toile.ecrire_texture(
                t,
                [self.colonne_courante, 0, 1, self.hauteur],
                &self.tampon_colonne,
            );
            self.colonne_courante = (self.colonne_courante + 1) % self.largeur;
        }
    }

    pub fn pre_remplir_demo(&mut self, toile: &mut Toile, c: &CouleursVisu, t_fin: f32) {
        let pas = 1.0 / 60.0;
        let debut = (t_fin - self.largeur as f32 * pas).max(0.0);
        for i in 0..self.largeur {
            let t = debut + i as f32 * pas;
            let mut trame = binamp_audio::trame_demonstration(t);
            trame.sequence = i as u64 + 1;
            self.alimenter(toile, c, &trame);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn peindre(
        &mut self,
        toile: &mut Toile,
        img: &mut Image,
        rep: u32,
        theme: &ThemeBinamp,
        c: &CouleursVisu,
        z: Zone,
        trame: &TrameAnalyse,
        densite: f32,
    ) {
        self.alimenter(toile, c, trame);
        let Some(t) = self.texture else {
            return;
        };

        let split_u = self.colonne_courante as f32 / self.largeur as f32;
        let w_gauche = z.l * (1.0 - split_u);
        let w_droite = z.l - w_gauche;

        if w_gauche > 0.5 {
            img.vignette(
                t,
                Vignette {
                    rect: [z.x, z.y, w_gauche, z.h],
                    uv: [split_u, 0.0, 1.0, 1.0],
                    teinte: Couleur([255, 255, 255, 255]),
                    repere: rep,
                    lecture: 0,
                },
            );
        }
        if w_droite > 0.5 {
            img.vignette(
                t,
                Vignette {
                    rect: [z.x + w_gauche, z.y, w_droite, z.h],
                    uv: [0.0, 0.0, split_u, 1.0],
                    teinte: Couleur([255, 255, 255, 255]),
                    repere: rep,
                    lecture: 0,
                },
            );
        }

        let reperes = [
            (0.10, "16k"),
            (0.32, "4k"),
            (0.55, "1k"),
            (0.76, "250"),
            (0.91, "60Hz"),
        ];
        let col_grille_repere = if c.clair {
            c.grille.alpha(0.60)
        } else {
            Couleur([255, 255, 255, 22])
        };
        let col_txt_repere = if c.clair {
            theme.texte_secondaire.alpha(0.85)
        } else {
            Couleur([210, 214, 222, 165])
        };
        let col_curseur = if c.clair {
            c.secondaire.alpha(0.32)
        } else {
            Couleur([255, 255, 255, 36])
        };

        for (part, label) in reperes {
            let y = z.y + z.h * part;
            if theme.budget != BudgetGraphique::Sobre {
                ligne(img, rep, z.x, y, z.droite(), y, col_grille_repere, 1.0);
            }
            ligne(img, rep, z.x, y, z.x + 6.0, y, c.primaire, 1.0);
            texte(
                toile,
                img,
                rep,
                label,
                &theme.police_mono,
                8.5,
                500.0,
                z.x + 9.0,
                y - 5.5,
                col_txt_repere,
                densite,
            );
        }
        ligne(
            img,
            rep,
            z.droite() - 1.5,
            z.y,
            z.droite() - 1.5,
            z.bas(),
            col_curseur,
            1.0,
        );
    }
}

impl Default for SpectrogrammeGpu {
    fn default() -> Self {
        Self::nouveau()
    }
}
