//! Analyseur de spectre FFT 64 bandes logarithmiques avec pics tombants et échelle dB.

use crate::dessin::{ligne, rect, texte, texte_droite, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::CouleursVisu;
use binamp_audio::{TrameAnalyse, NB_BANDES};
use toile::{Couleur, Image, Toile};

#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    trame: &TrameAnalyse,
    densite: f32,
) {
    let marge_x = 10.0;
    let marge_bas = 18.0;
    let marge_haut = 10.0;
    let zone = Zone::new(
        z.x + marge_x,
        z.y + marge_haut,
        (z.l - 2.0 * marge_x).max(16.0),
        (z.h - marge_haut - marge_bas).max(16.0),
    );

    let col_txt_db = if c.clair {
        theme.texte_secondaire.alpha(0.75)
    } else {
        Couleur([140, 146, 158, 140])
    };
    for (part, txt) in [(0.25, "-12"), (0.50, "-24"), (0.75, "-42")] {
        let y = zone.y + zone.h * part;
        ligne(img, rep, zone.x, y, zone.droite(), y, c.grille, 1.0);
        texte_droite(
            toile,
            img,
            rep,
            txt,
            &theme.police_mono,
            8.5,
            500.0,
            Zone::new(zone.x, y - 6.0, zone.l, 12.0),
            2.0,
            col_txt_db,
            densite,
        );
    }

    let pas = zone.l / NB_BANDES as f32;
    let gap = if pas > 6.0 { 2.5 } else { 1.5 };
    let largeur_barre = (pas - gap).max(1.5);

    for i in 0..NB_BANDES {
        let v = trame.bandes[i].clamp(0.0, 1.0);
        let p = trame.pics[i].clamp(0.0, 1.0);
        let freq_part = i as f32 / (NB_BANDES - 1) as f32;
        let bx = zone.x + i as f32 * pas + gap * 0.5;
        let bh = (v * zone.h).max(1.0);
        let by = zone.bas() - bh;

        let c_sommet = c.rampe(0.35 + v * 0.65);
        let c_bas = melanger(c.fond, c.rampe(0.25 + freq_part * 0.35), 0.52);

        if theme.budget == BudgetGraphique::Sobre {
            rect(img, rep, Zone::new(bx, by, largeur_barre, bh), c_sommet);
        } else {
            let h_bas = bh * 0.45;
            let h_haut = (bh - h_bas).max(1.0);
            rect(img, rep, Zone::new(bx, zone.bas() - h_bas, largeur_barre, h_bas), c_bas);
            rect(img, rep, Zone::new(bx, by, largeur_barre, h_haut), c_sommet);
        }

        if p > 0.02 {
            let py = (zone.bas() - p * zone.h).clamp(zone.y, zone.bas() - 1.5);
            rect(img, rep, Zone::new(bx, py, largeur_barre, 1.5), c.crete);
        }
    }

    ligne(
        img,
        rep,
        zone.x,
        zone.bas() + 1.0,
        zone.droite(),
        zone.bas() + 1.0,
        theme.bord_fort,
        1.0,
    );
    let col_txt_freq = if c.clair {
        theme.texte_secondaire.alpha(0.85)
    } else {
        Couleur([140, 146, 158, 175])
    };
    for (part, lbl) in [
        (0.02, "32"),
        (0.18, "125"),
        (0.36, "500"),
        (0.55, "1k"),
        (0.74, "4k"),
        (0.92, "16k"),
    ] {
        texte(
            toile,
            img,
            rep,
            lbl,
            &theme.police_mono,
            8.5,
            500.0,
            zone.x + zone.l * part,
            zone.bas() + 3.0,
            col_txt_freq,
            densite,
        );
    }
}
