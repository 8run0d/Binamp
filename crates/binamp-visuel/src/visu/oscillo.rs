//! Oscilloscope stéréo déclenché sur passage à zéro + figure de phase Lissajous en encart.

use crate::dessin::{cadre, ligne, texte, Zone};
use crate::theme::{BudgetGraphique, ThemeBinamp};
use crate::visu::palette::CouleursVisu;
use binamp_audio::{TrameAnalyse, NB_POINTS_OSCILLO};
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
    let mid = z.y + z.h * 0.5;
    let amp = z.h * 0.42;

    for k in 1..4 {
        let y = z.y + z.h * (k as f32 / 4.0);
        ligne(img, rep, z.x, y, z.droite(), y, c.grille, 1.0);
    }
    for k in 1..8 {
        let x = z.x + z.l * (k as f32 / 8.0);
        ligne(img, rep, x, z.y, x, z.bas(), c.grille, 1.0);
    }
    ligne(img, rep, z.x, mid, z.droite(), mid, theme.bord_fort, 1.0);

    let pas = z.l / (NB_POINTS_OSCILLO - 1) as f32;
    let c_fil_vif = if c.palette == crate::visu::palette::PaletteVisu::Accent {
        c.crete
    } else {
        c.primaire
    };
    let c_fil_sec = if c.palette == crate::visu::palette::PaletteVisu::Accent {
        c.primaire.alpha(0.55)
    } else {
        c.secondaire.alpha(0.50)
    };

    // Canal droit en arrière-plan fin et précis
    let mut pd = (z.x, mid - trame.oscillo_d[0] * amp);
    for i in 1..NB_POINTS_OSCILLO {
        let nx = z.x + i as f32 * pas;
        let ny = mid - trame.oscillo_d[i] * amp;
        ligne(img, rep, pd.0, pd.1, nx, ny, c_fil_sec, 0.95);
        pd = (nx, ny);
    }

    // Double passe optique (aura fine discrète + cœur net haute précision)
    if theme.budget != BudgetGraphique::Sobre {
        let mut pg = (z.x, mid - trame.oscillo_g[0] * amp);
        for i in 1..NB_POINTS_OSCILLO {
            let nx = z.x + i as f32 * pas;
            let ny = mid - trame.oscillo_g[i] * amp;
            ligne(img, rep, pg.0, pg.1, nx, ny, c.primaire.alpha(0.20), 2.4);
            pg = (nx, ny);
        }
    }

    let mut pg = (z.x, mid - trame.oscillo_g[0] * amp);
    for i in 1..NB_POINTS_OSCILLO {
        let nx = z.x + i as f32 * pas;
        let ny = mid - trame.oscillo_g[i] * amp;
        ligne(img, rep, pg.0, pg.1, nx, ny, c_fil_vif, 1.15);
        pg = (nx, ny);
    }

    // Encart Lissajous (corrélation stéréo X=L, Y=R) si l'espace suffit
    if z.l >= 280.0 && z.h >= 120.0 && theme.budget != BudgetGraphique::Sobre {
        let cote = (z.h * 0.36).clamp(54.0, 96.0);
        let zl = Zone::new(z.droite() - cote - 8.0, z.y + 8.0, cote, cote);
        cadre(img, rep, zl, c.fond.alpha(0.85), c.grille, 1.0);
        let [cx, cy] = zl.centre();
        let r = cote * 0.42;
        ligne(img, rep, zl.x + 4.0, cy, zl.droite() - 4.0, cy, c.grille, 1.0);
        ligne(img, rep, cx, zl.y + 4.0, cx, zl.bas() - 4.0, c.grille, 1.0);
        let mut prev = (cx + trame.oscillo_g[0] * r, cy - trame.oscillo_d[0] * r);
        for i in (2..NB_POINTS_OSCILLO).step_by(2) {
            let nx = cx + trame.oscillo_g[i] * r;
            let ny = cy - trame.oscillo_d[i] * r;
            ligne(img, rep, prev.0, prev.1, nx, ny, c.primaire.alpha(0.75), 1.0);
            prev = (nx, ny);
        }
    }

    let col_legende = if c.clair {
        theme.texte_secondaire.alpha(0.82)
    } else {
        Couleur([170, 176, 188, 175])
    };
    texte(
        toile,
        img,
        rep,
        "L/R STÉRÉO  ·  [ TRIG 0+ ]",
        &theme.police_mono,
        9.0,
        600.0,
        z.x + 8.0,
        z.y + 6.0,
        col_legende,
        densite,
    );
}
