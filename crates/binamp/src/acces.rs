//! Arbre d'accessibilité AccessKit de Binamp : fenêtre principale, piste en cours,
//! commandes de transport, curseurs volume et position, recherche et liste de lecture.

use crate::panneau_playlist::GeometriePlaylist;
use binamp_audio::EtatLecture;
use binamp_biblio::{formater_duree, ModeRepetition, Playlist};
use binamp_visuel::{AnneauCirculaire, GeometrieLegere, GeometrieTransport, Zone};
use hote::accesskit::{
    Action, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use hote::Taille;

pub const ID_RACINE: NodeId = NodeId(1);
pub const ID_PISTE_COURANTE: NodeId = NodeId(2);
pub const ID_TRANSPORT: NodeId = NodeId(3);
pub const ID_BTN_PRECEDENT: NodeId = NodeId(10);
pub const ID_BTN_PLAY_PAUSE: NodeId = NodeId(11);
pub const ID_BTN_STOP: NodeId = NodeId(12);
pub const ID_BTN_SUIVANT: NodeId = NodeId(13);
pub const ID_BTN_ALEATOIRE: NodeId = NodeId(14);
pub const ID_BTN_REPETITION: NodeId = NodeId(15);
pub const ID_VOLUME: NodeId = NodeId(20);
pub const ID_POSITION: NodeId = NodeId(21);
pub const ID_RECHERCHE: NodeId = NodeId(30);
pub const ID_PLAYLIST: NodeId = NodeId(40);

const BASE_ID_PISTE: u64 = 1000;
const MAX_PISTES_ACCES: usize = 128;

/// Identifiant AccessKit stable d'une piste dans la playlist.
pub const fn id_piste_acces(index: usize) -> NodeId {
    NodeId(BASE_ID_PISTE + index as u64)
}

/// Retrouve l'indice de piste associé à un `NodeId`, s'il s'agit d'une entrée de playlist.
pub const fn index_piste_depuis_id(id: NodeId) -> Option<usize> {
    if id.0 >= BASE_ID_PISTE {
        Some((id.0 - BASE_ID_PISTE) as usize)
    } else {
        None
    }
}

/// Données instantanées nécessaires pour construire l'arbre d'accessibilité.
pub struct ContexteAcces<'a> {
    pub taille: Taille,
    pub titre: &'a str,
    pub artiste: &'a str,
    pub etat: EtatLecture,
    pub position_sec: f64,
    pub duree_sec: f64,
    pub volume: f32,
    pub muet: bool,
    pub aleatoire: bool,
    pub repetition: ModeRepetition,
    pub mode_leger: bool,
    pub filtre: &'a str,
    pub filtre_actif: bool,
    pub selection_playlist: Option<usize>,
    pub playlist: &'a Playlist,
    pub geo_transport: &'a GeometrieTransport,
    pub geo_leger: &'a GeometrieLegere,
    pub geo_playlist: &'a GeometriePlaylist,
    pub focus: Option<NodeId>,
}

fn rect_zone(z: Zone) -> Option<Rect> {
    if z.l > 0.0 && z.h > 0.0 {
        Some(Rect::new(
            f64::from(z.x),
            f64::from(z.y),
            f64::from(z.x + z.l),
            f64::from(z.y + z.h),
        ))
    } else {
        None
    }
}

fn rect_anneau(a: AnneauCirculaire) -> Option<Rect> {
    if a.rayon_ext > 0.0 {
        Some(Rect::new(
            f64::from(a.centre[0] - a.rayon_ext),
            f64::from(a.centre[1] - a.rayon_ext),
            f64::from(a.centre[0] + a.rayon_ext),
            f64::from(a.centre[1] + a.rayon_ext),
        ))
    } else {
        None
    }
}

fn poser_bounds(noeud: &mut Node, rect: Option<Rect>) {
    if let Some(r) = rect {
        noeud.set_bounds(r);
    }
}

fn bouton_acces(label: &str, zone: Zone) -> Node {
    let mut n = Node::new(Role::Button);
    n.set_label(label);
    n.add_action(Action::Focus);
    n.add_action(Action::Click);
    poser_bounds(&mut n, rect_zone(zone));
    n
}

fn libelle_etat(etat: EtatLecture) -> &'static str {
    match etat {
        EtatLecture::EnLecture => "En lecture",
        EtatLecture::EnPause => "En pause",
        EtatLecture::Arrete => "À l'arrêt",
    }
}

fn libelle_repetition(rep: ModeRepetition) -> &'static str {
    match rep {
        ModeRepetition::Aucune => "Désactivée",
        ModeRepetition::Liste => "Toute la liste",
        ModeRepetition::Piste => "Piste en boucle",
    }
}

/// Construit l'arbre AccessKit complet de la fenêtre principale de Binamp.
pub fn construire_arbre(ctx: &ContexteAcces<'_>) -> TreeUpdate {
    let mut noeuds: Vec<(NodeId, Node)> = Vec::with_capacity(32);

    // 1. Piste en cours
    let mut piste_noeud = Node::new(Role::Status);
    piste_noeud.set_label("Piste en cours");
    let texte_piste = if ctx.titre.trim().is_empty() {
        "Aucune piste".to_string()
    } else if ctx.artiste.trim().is_empty() {
        ctx.titre.to_string()
    } else {
        format!("{} — {}", ctx.titre, ctx.artiste)
    };
    piste_noeud.set_value(texte_piste);
    piste_noeud.set_description(format!(
        "{} · {} / {}",
        libelle_etat(ctx.etat),
        formater_duree(ctx.position_sec.max(0.0)),
        formater_duree(ctx.duree_sec.max(0.0)),
    ));
    let z_titre = if ctx.mode_leger {
        ctx.geo_leger.zone_titre
    } else {
        ctx.geo_transport.zone_titre
    };
    poser_bounds(&mut piste_noeud, rect_zone(z_titre));
    noeuds.push((ID_PISTE_COURANTE, piste_noeud));

    // 2. Commandes de transport
    let (z_prec, z_play, z_stop, z_suiv) = if ctx.mode_leger {
        (
            ctx.geo_leger.precedent,
            ctx.geo_leger.lecture,
            ctx.geo_leger.stop,
            ctx.geo_leger.suivant,
        )
    } else {
        (
            ctx.geo_transport.precedent,
            ctx.geo_transport.lecture,
            ctx.geo_transport.stop,
            ctx.geo_transport.suivant,
        )
    };

    let btn_prec = bouton_acces("Piste précédente", z_prec);
    let mut btn_play = bouton_acces(
        if ctx.etat == EtatLecture::EnLecture {
            "Pause"
        } else {
            "Lecture"
        },
        z_play,
    );
    btn_play.set_description("Lecture / Pause");
    let btn_stop = bouton_acces("Stop", z_stop);
    let btn_suiv = bouton_acces("Piste suivante", z_suiv);

    let mut btn_alea = bouton_acces("Lecture aléatoire", ctx.geo_transport.aleatoire);
    btn_alea.set_toggled(if ctx.aleatoire {
        Toggled::True
    } else {
        Toggled::False
    });

    let mut btn_rep = bouton_acces("Répétition", ctx.geo_transport.repetition);
    btn_rep.set_value(libelle_repetition(ctx.repetition));
    btn_rep.set_toggled(if ctx.repetition == ModeRepetition::Aucune {
        Toggled::False
    } else {
        Toggled::True
    });

    let mut barre_transport = Node::new(Role::Toolbar);
    barre_transport.set_label("Commandes de transport");
    barre_transport.set_children(vec![
        ID_BTN_PRECEDENT,
        ID_BTN_PLAY_PAUSE,
        ID_BTN_STOP,
        ID_BTN_SUIVANT,
        ID_BTN_ALEATOIRE,
        ID_BTN_REPETITION,
    ]);
    poser_bounds(&mut barre_transport, rect_zone(ctx.geo_transport.zone_corps));

    noeuds.push((ID_TRANSPORT, barre_transport));
    noeuds.push((ID_BTN_PRECEDENT, btn_prec));
    noeuds.push((ID_BTN_PLAY_PAUSE, btn_play));
    noeuds.push((ID_BTN_STOP, btn_stop));
    noeuds.push((ID_BTN_SUIVANT, btn_suiv));
    noeuds.push((ID_BTN_ALEATOIRE, btn_alea));
    noeuds.push((ID_BTN_REPETITION, btn_rep));

    // 3. Curseur Volume
    let vol_pct = f64::from((ctx.volume.clamp(0.0, 1.0) * 100.0).round());
    let mut curseur_vol = Node::new(Role::Slider);
    curseur_vol.set_label("Volume");
    curseur_vol.set_numeric_value(vol_pct);
    curseur_vol.set_min_numeric_value(0.0);
    curseur_vol.set_max_numeric_value(100.0);
    curseur_vol.set_numeric_value_step(5.0);
    curseur_vol.set_value(if ctx.muet {
        format!("{vol_pct:.0} % (muet)")
    } else {
        format!("{vol_pct:.0} %")
    });
    curseur_vol.add_action(Action::Focus);
    curseur_vol.add_action(Action::Increment);
    curseur_vol.add_action(Action::Decrement);
    curseur_vol.add_action(Action::SetValue);
    let bounds_vol = if ctx.mode_leger {
        rect_zone(ctx.geo_leger.barre_volume)
    } else {
        rect_zone(ctx.geo_transport.barre_volume)
            .or_else(|| ctx.geo_transport.anneau_volume.and_then(rect_anneau))
    };
    poser_bounds(&mut curseur_vol, bounds_vol);
    noeuds.push((ID_VOLUME, curseur_vol));

    // 4. Curseur Position de lecture
    let duree = ctx.duree_sec.max(0.0);
    let pos = ctx.position_sec.clamp(0.0, duree.max(ctx.position_sec.max(0.0)));
    let mut curseur_pos = Node::new(Role::Slider);
    curseur_pos.set_label("Position de lecture");
    curseur_pos.set_numeric_value(pos);
    curseur_pos.set_min_numeric_value(0.0);
    curseur_pos.set_max_numeric_value(duree);
    curseur_pos.set_numeric_value_step(5.0);
    curseur_pos.set_value(format!(
        "{} / {}",
        formater_duree(pos),
        formater_duree(duree)
    ));
    curseur_pos.add_action(Action::Focus);
    curseur_pos.add_action(Action::Increment);
    curseur_pos.add_action(Action::Decrement);
    curseur_pos.add_action(Action::SetValue);
    let bounds_pos = if ctx.mode_leger {
        rect_zone(ctx.geo_leger.barre_prog)
    } else {
        rect_zone(ctx.geo_transport.forme_onde)
            .or_else(|| ctx.geo_transport.anneau_onde.and_then(rect_anneau))
    };
    poser_bounds(&mut curseur_pos, bounds_pos);
    noeuds.push((ID_POSITION, curseur_pos));

    // 5. Barre de recherche de la bibliothèque / playlist
    let mut champ_recherche = Node::new(Role::SearchInput);
    champ_recherche.set_label("Rechercher dans la bibliothèque");
    champ_recherche.set_placeholder("Filtrer les pistes...");
    champ_recherche.set_value(ctx.filtre);
    champ_recherche.add_action(Action::Focus);
    champ_recherche.add_action(Action::Click);
    champ_recherche.add_action(Action::SetValue);
    poser_bounds(&mut champ_recherche, rect_zone(ctx.geo_playlist.champ_filtre));
    noeuds.push((ID_RECHERCHE, champ_recherche));

    // 6. Liste de lecture et pistes visibles
    let mut enfants_playlist: Vec<NodeId> = Vec::new();
    let mut noeuds_pistes: Vec<(NodeId, Node)> = Vec::new();

    if !ctx.geo_playlist.lignes.is_empty() {
        let total = ctx.geo_playlist.lignes.len().min(MAX_PISTES_ACCES);
        for (rang, ligne) in ctx.geo_playlist.lignes.iter().take(total).enumerate() {
            let Some(piste) = ctx.playlist.pistes.get(ligne.index) else {
                continue;
            };
            let id_p = id_piste_acces(ligne.index);
            if enfants_playlist.contains(&id_p) {
                continue;
            }
            let n = construire_noeud_piste(
                piste.titre.as_str(),
                piste.artiste.as_str(),
                ligne.index,
                rang + 1,
                total,
                ctx.selection_playlist == Some(ligne.index)
                    || ctx.playlist.index_courant == Some(ligne.index),
                Some(ligne.zone_ligne),
            );
            enfants_playlist.push(id_p);
            noeuds_pistes.push((id_p, n));
        }
    } else {
        let indices = ctx.playlist.filtrer(ctx.filtre);
        let total = indices.len().min(MAX_PISTES_ACCES);
        for (rang, &idx) in indices.iter().take(total).enumerate() {
            let Some(piste) = ctx.playlist.pistes.get(idx) else {
                continue;
            };
            let id_p = id_piste_acces(idx);
            let n = construire_noeud_piste(
                piste.titre.as_str(),
                piste.artiste.as_str(),
                idx,
                rang + 1,
                total,
                ctx.selection_playlist == Some(idx) || ctx.playlist.index_courant == Some(idx),
                None,
            );
            enfants_playlist.push(id_p);
            noeuds_pistes.push((id_p, n));
        }
    }

    let mut liste_noeud = Node::new(Role::ListBox);
    liste_noeud.set_label(format!(
        "Liste de lecture ({} piste{})",
        ctx.playlist.len(),
        if ctx.playlist.len() > 1 { "s" } else { "" }
    ));
    liste_noeud.set_children(enfants_playlist.clone());
    if let Some(idx_actif) = ctx.selection_playlist.or(ctx.playlist.index_courant) {
        let id_actif = id_piste_acces(idx_actif);
        if enfants_playlist.contains(&id_actif) {
            liste_noeud.set_active_descendant(id_actif);
        }
    }
    poser_bounds(&mut liste_noeud, rect_zone(ctx.geo_playlist.zone_liste));
    noeuds.push((ID_PLAYLIST, liste_noeud));
    noeuds.extend(noeuds_pistes);

    // 7. Fenêtre principale racine
    let mut racine = Node::new(Role::Window);
    racine.set_label("Binamp");
    racine.set_bounds(Rect::new(
        0.0,
        0.0,
        f64::from(ctx.taille.largeur.max(1.0)),
        f64::from(ctx.taille.hauteur.max(1.0)),
    ));
    racine.set_children(vec![
        ID_PISTE_COURANTE,
        ID_TRANSPORT,
        ID_VOLUME,
        ID_POSITION,
        ID_RECHERCHE,
        ID_PLAYLIST,
    ]);
    noeuds.insert(0, (ID_RACINE, racine));

    // Focus garanti présent dans les nœuds publiés
    let focus_cible = if ctx.filtre_actif {
        ID_RECHERCHE
    } else if let Some(f) = ctx.focus {
        if noeuds.iter().any(|(id, _)| *id == f) {
            f
        } else {
            ID_RACINE
        }
    } else {
        ID_RACINE
    };

    let mut info = TreeInfo::new(ID_RACINE);
    info.toolkit_name = Some("BVue".into());
    info.toolkit_version = Some(hote::VERSION.into());

    TreeUpdate {
        nodes: noeuds,
        tree: Some(info),
        tree_id: TreeId::ROOT,
        focus: focus_cible,
    }
}

fn construire_noeud_piste(
    titre: &str,
    artiste: &str,
    index: usize,
    position: usize,
    taille_ensemble: usize,
    selectionnee: bool,
    zone: Option<Zone>,
) -> Node {
    let mut n = Node::new(Role::ListBoxOption);
    let label = if titre.trim().is_empty() {
        format!("Piste {}", index + 1)
    } else if artiste.trim().is_empty() {
        titre.to_string()
    } else {
        format!("{titre} — {artiste}")
    };
    n.set_label(label);
    n.set_selected(selectionnee);
    n.set_position_in_set(position);
    n.set_size_of_set(taille_ensemble);
    n.add_action(Action::Focus);
    n.add_action(Action::Click);
    if let Some(z) = zone {
        poser_bounds(&mut n, rect_zone(z));
    }
    n
}
