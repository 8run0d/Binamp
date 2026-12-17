//! Assistant graphique Win32 natif (5 étapes, DPI-aware, police Segoe UI, bandeau Jaune Balise).
//!
//! Architecture sans réentrance `RefCell` : les handles Win32 (`RessourcesUi`, `Copy`) sont immuables
//! une fois la fenêtre créée, et l'état mutable (`EtatLogique`) n'est jamais emprunté pendant un appel
//! Win32 susceptible de réentrer dans `wnd_proc` (`ShowWindow`, `SetWindowTextW`, `EnableWindow`,
//! `MessageBoxW`, `SHBrowseForFolderW`).

use crate::install::{
    self, executer_desinstallation, executer_installation, windows_impl::vers_utf16,
    ErreurElevation, OptionsInstallation, ResultatInstallation,
};
use std::cell::RefCell;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    InvalidateRect, SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS,
    DEFAULT_CHARSET, DEFAULT_PITCH, FF_SWISS, FW_BOLD, FW_NORMAL, FW_SEMIBOLD, HBRUSH, HFONT,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT,
};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_PROGRESS_CLASS, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
    PBM_SETPOS, PBM_SETRANGE32, PROGRESS_CLASSW,
};
use windows_sys::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForSystem, SetProcessDpiAwarenessContext,
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::Shell::{
    SHBrowseForFolderW, SHGetPathFromIDListW, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS,
    BROWSEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, DrawIconEx, GetMessageW,
    GetSystemMetrics, GetWindowTextLengthW, GetWindowTextW, IsDialogMessageW, LoadCursorW,
    LoadImageW, MessageBoxW, PostMessageW, PostQuitMessage, RegisterClassExW, SendMessageW,
    SetWindowTextW, ShowWindow, TranslateMessage, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX,
    BS_DEFPUSHBUTTON, BS_PUSHBUTTON, DI_NORMAL, ES_AUTOHSCROLL, ES_MULTILINE, ES_READONLY, HICON,
    IDC_ARROW, IDYES, IMAGE_ICON, LR_DEFAULTSIZE, MB_ICONERROR, MB_ICONINFORMATION,
    MB_ICONQUESTION, MB_ICONWARNING, MB_OK, MB_YESNO, MSG, SM_CXSCREEN, SM_CYSCREEN, SW_HIDE,
    SW_SHOW, WM_APP,
    WM_CLOSE, WM_COMMAND, WM_CTLCOLORBTN, WM_CTLCOLORSTATIC, WM_DESTROY, WM_PAINT, WM_SETFONT,
    WNDCLASSEXW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE, WS_MINIMIZEBOX, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};

const SS_LEFT: u32 = 0x0000_0000;
const BN_CLICKED: u32 = 0;
const BCM_SETSHIELD: u32 = 0x160C;

const ID_BTN_PRECEDENT: i32 = 1001;
const ID_BTN_SUIVANT: i32 = 1002;
const ID_BTN_ANNULER: i32 = 1003;
const ID_CHK_LICENCE: i32 = 1010;
const ID_EDIT_LICENCE: i32 = 1011;
const ID_EDIT_DOSSIER: i32 = 1020;
const ID_BTN_PARCOURIR: i32 = 1021;
const ID_CHK_PACK_THEMES: i32 = 1025;
const ID_CHK_PACK_DECOS: i32 = 1026;
const ID_CHK_PACK_VISUS: i32 = 1027;
const ID_CHK_PACK_FX: i32 = 1028;
const ID_CHK_PACK_MINIMAL: i32 = 1029;
const ID_CHK_ASSOC: i32 = 1030;
const ID_CHK_BUREAU: i32 = 1031;
const ID_CHK_MENU: i32 = 1032;
const ID_CHK_RESET_REGLAGES: i32 = 1033;
const ID_PROG_BAR: i32 = 1040;
const ID_LBL_STATUT: i32 = 1041;
const ID_CHK_LANCER: i32 = 1050;

const CLIENT_W: i32 = 600;
const CLIENT_H: i32 = 456;

const WM_PROGRES: u32 = WM_APP + 1;
const WM_FIN_INSTALL: u32 = WM_APP + 2;

const TITRE_BIENVENUE: &str = "Bienvenue sur le programme d'installation de Binamp --- bdp";
const TEXTE_LICENCE: &str = "C'est libre et ouvert, vous ne me devez rien, je ne vous dois rien, \
vous pouvez toucher à ce que vous voulez et modifier ce que vous voulez.\r\n\r\n\
Bisous.\r\n\
Bruno Del Piero\r\n\r\n\
------------------------------------------------------------\r\n\
BSD Zero Clause License (0BSD)\r\n\
Copyright (C) 2026 Bruno Del Piero\r\n\r\n\
Permission to use, copy, modify, and/or distribute this software for any \
purpose with or without fee is hereby granted.\r\n\r\n\
THE SOFTWARE IS PROVIDED \"AS IS\" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH \
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY \
AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, \
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM \
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR \
OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR \
PERFORMANCE OF THIS SOFTWARE.";

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Bienvenue,
    Licence,
    Emplacement,
    Packs,
    Options,
    Installation,
    Termine,
}

/// Tous les handles Win32 : créés une fois, copiés par valeur (`Copy`), jamais verrouillés pendant les appels Win32.
#[derive(Clone, Copy)]
struct RessourcesUi {
    hwnd: HWND,
    dpi: i32,
    police_normale: HFONT,
    police_gras: HFONT,
    police_titre: HFONT,
    police_licence: HFONT,
    brosse_fond: HBRUSH,
    brosse_entete: HBRUSH,
    brosse_accent: HBRUSH,
    brosse_pied: HBRUSH,
    brosse_sep: HBRUSH,
    icone: HICON,

    btn_precedent: HWND,
    btn_suivant: HWND,
    btn_annuler: HWND,

    lbl_bienvenue_corps: HWND,
    lbl_bienvenue_notes: HWND,

    lbl_licence_intro: HWND,
    edit_licence: HWND,
    chk_licence: HWND,

    lbl_dossier_intro: HWND,
    edit_dossier: HWND,
    btn_parcourir: HWND,
    lbl_dossier_info: HWND,

    lbl_packs_intro: HWND,
    chk_pack_themes: HWND,
    chk_pack_decos: HWND,
    chk_pack_visus: HWND,
    chk_pack_fx: HWND,
    chk_pack_minimal: HWND,
    lbl_packs_note: HWND,

    lbl_options_intro: HWND,
    chk_assoc: HWND,
    lbl_assoc_detail: HWND,
    chk_bureau: HWND,
    chk_menu: HWND,
    chk_reset_reglages: HWND,
    lbl_reset_reglages_detail: HWND,
    anciens_reglages_detectes: bool,
    est_eleve: bool,

    lbl_statut: HWND,
    prog_bar: HWND,
    lbl_termine_corps: HWND,
    chk_lancer: HWND,
}

/// Issue du thread d'installation (incluant une éventuelle annulation UAC).
enum IssueInstallation {
    Reussite(ResultatInstallation),
    UacAnnule,
    Echec {
        message: String,
        peut_proposer_admin: bool,
    },
}

/// État logique minimal, uniquement accédé par lectures/écritures brèves sans appel Win32 à l'intérieur.
struct EtatLogique {
    page: Page,
    licence_acceptee: bool,
    en_cours: bool,
    anti_rebond_actif: bool,
    dernier_changement_page: Option<Instant>,
    exe_installe: Option<PathBuf>,
    statut_texte: Arc<Mutex<String>>,
    resultat: Arc<Mutex<Option<IssueInstallation>>>,
}

thread_local! {
    static RESSOURCES: RefCell<Option<RessourcesUi>> = const { RefCell::new(None) };
    static LOGIQUE: RefCell<Option<EtatLogique>> = const { RefCell::new(None) };
}

fn obtenir_ressources() -> Option<RessourcesUi> {
    RESSOURCES.with(|c| c.try_borrow().ok().and_then(|g| *g))
}

fn lire_page_et_flags() -> Option<(Page, bool, bool)> {
    LOGIQUE.with(|c| {
        c.try_borrow()
            .ok()
            .and_then(|g| g.as_ref().map(|l| (l.page, l.licence_acceptee, l.en_cours)))
    })
}

fn s(px: i32, dpi: i32) -> i32 {
    (px * dpi + 48) / 96
}

unsafe fn creer_police(taille_pt: i32, poids: i32, dpi: i32, nom: &str) -> HFONT {
    let hauteur = -((taille_pt * dpi) / 72);
    let nom_w = vers_utf16(nom);
    CreateFontW(
        hauteur,
        0,
        0,
        0,
        poids,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        OUT_DEFAULT_PRECIS as u32,
        CLIP_DEFAULT_PRECIS as u32,
        CLEARTYPE_QUALITY as u32,
        (DEFAULT_PITCH | FF_SWISS) as u32,
        nom_w.as_ptr(),
    )
}

unsafe fn poser_police(ctrl: HWND, police: HFONT) {
    SendMessageW(ctrl, WM_SETFONT, police as WPARAM, 1);
}

#[allow(clippy::too_many_arguments)]
unsafe fn creer_ctrl(
    parent: HWND,
    hinst: HINSTANCE,
    classe: &str,
    texte: &str,
    style: u32,
    ex_style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: i32,
    police: HFONT,
) -> HWND {
    let cls_w = vers_utf16(classe);
    let txt_w = vers_utf16(texte);
    let hwnd = CreateWindowExW(
        ex_style,
        cls_w.as_ptr(),
        txt_w.as_ptr(),
        style,
        x,
        y,
        w,
        h,
        parent,
        id as isize as _,
        hinst,
        null(),
    );
    poser_police(hwnd, police);
    hwnd
}

unsafe fn definir_texte(ctrl: HWND, texte: &str) {
    let w = vers_utf16(texte);
    SetWindowTextW(ctrl, w.as_ptr());
}

unsafe fn lire_texte(ctrl: HWND) -> String {
    let len = GetWindowTextLengthW(ctrl);
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len as usize) + 1];
    let n = GetWindowTextW(ctrl, buf.as_mut_ptr(), buf.len() as i32) as usize;
    String::from_utf16_lossy(&buf[..n])
}

unsafe fn est_coche(ctrl: HWND) -> bool {
    SendMessageW(ctrl, BM_GETCHECK, 0, 0) != 0
}

unsafe fn cocher(ctrl: HWND, oui: bool) {
    SendMessageW(ctrl, BM_SETCHECK, if oui { 1 } else { 0 }, 0);
}

unsafe fn montrer(ctrl: HWND, oui: bool) {
    ShowWindow(ctrl, if oui { SW_SHOW } else { SW_HIDE });
}

unsafe fn definir_bouclier_uac(btn: HWND, actif: bool) {
    SendMessageW(btn, BCM_SETSHIELD, 0, if actif { 1 } else { 0 });
}

unsafe fn mettre_a_jour_bouclier_options(r: RessourcesUi) {
    let besoin_uac = r.anciens_reglages_detectes && est_coche(r.chk_reset_reglages) && !r.est_eleve;
    definir_bouclier_uac(r.btn_suivant, besoin_uac);
}

fn titre_entete(page: Page) -> (&'static str, &'static str) {
    match page {
        Page::Bienvenue => (
            TITRE_BIENVENUE,
            "Étape 1/5 · Lecteur audio natif · léger · sans dépendance",
        ),
        Page::Licence => (
            "Étape 2/5 — Licence d'utilisation",
            "Veuillez lire et accepter la licence pour continuer.",
        ),
        Page::Emplacement => (
            "Étape 3/5 — Emplacement d'installation",
            "Sélectionnez le dossier où Binamp sera installé.",
        ),
        Page::Packs => (
            "Étape 4/5 — Choisir les packs à installer",
            "Tout est coché par défaut, ou choisissez une installation minimale.",
        ),
        Page::Options => (
            "Étape 5/5 — Options et nettoyage",
            "Choisissez les intégrations Windows et options de remise au propre.",
        ),
        Page::Installation => (
            "Installation en cours…",
            "Veuillez patienter pendant la remise au propre et la copie des fichiers.",
        ),
        Page::Termine => (
            "Installation terminée",
            "Binamp est prêt à être utilisé sur cet ordinateur.",
        ),
    }
}

/// Met à jour la visibilité et l'état de tous les contrôles pour `(page, licence_acceptee)`.
/// Aucun `RefCell` n'est emprunté pendant cet appel.
unsafe fn synchroniser_page(r: RessourcesUi, p: Page, licence_acceptee: bool) {
    montrer(r.lbl_bienvenue_corps, p == Page::Bienvenue);
    montrer(r.lbl_bienvenue_notes, p == Page::Bienvenue);

    montrer(r.lbl_licence_intro, p == Page::Licence);
    montrer(r.edit_licence, p == Page::Licence);
    montrer(r.chk_licence, p == Page::Licence);

    montrer(r.lbl_dossier_intro, p == Page::Emplacement);
    montrer(r.edit_dossier, p == Page::Emplacement);
    montrer(r.btn_parcourir, p == Page::Emplacement);
    montrer(r.lbl_dossier_info, p == Page::Emplacement);

    montrer(r.lbl_packs_intro, p == Page::Packs);
    montrer(r.chk_pack_themes, p == Page::Packs);
    montrer(r.chk_pack_decos, p == Page::Packs);
    montrer(r.chk_pack_visus, p == Page::Packs);
    montrer(r.chk_pack_fx, p == Page::Packs);
    montrer(r.chk_pack_minimal, p == Page::Packs);
    montrer(r.lbl_packs_note, p == Page::Packs);

    montrer(r.lbl_options_intro, p == Page::Options);
    montrer(r.chk_assoc, p == Page::Options);
    montrer(r.lbl_assoc_detail, p == Page::Options);
    montrer(r.chk_bureau, p == Page::Options);
    montrer(r.chk_menu, p == Page::Options);
    montrer(
        r.chk_reset_reglages,
        p == Page::Options && r.anciens_reglages_detectes,
    );
    montrer(
        r.lbl_reset_reglages_detail,
        p == Page::Options && r.anciens_reglages_detectes,
    );

    montrer(r.lbl_statut, p == Page::Installation);
    montrer(r.prog_bar, p == Page::Installation);

    montrer(r.lbl_termine_corps, p == Page::Termine);
    montrer(r.chk_lancer, p == Page::Termine);

    match p {
        Page::Bienvenue => {
            EnableWindow(r.btn_precedent, 0);
            EnableWindow(r.btn_suivant, 1);
            EnableWindow(r.btn_annuler, 1);
            montrer(r.btn_annuler, true);
            definir_bouclier_uac(r.btn_suivant, false);
            definir_texte(r.btn_suivant, "Suivant  >");
            definir_texte(r.btn_annuler, "Annuler");
        }
        Page::Licence => {
            EnableWindow(r.btn_precedent, 1);
            EnableWindow(r.btn_suivant, if licence_acceptee { 1 } else { 0 });
            EnableWindow(r.btn_annuler, 1);
            definir_bouclier_uac(r.btn_suivant, false);
            definir_texte(r.btn_suivant, "Suivant  >");
        }
        Page::Emplacement | Page::Packs => {
            EnableWindow(r.btn_precedent, 1);
            EnableWindow(r.btn_suivant, 1);
            EnableWindow(r.btn_annuler, 1);
            definir_bouclier_uac(r.btn_suivant, false);
            definir_texte(r.btn_suivant, "Suivant  >");
        }
        Page::Options => {
            EnableWindow(r.btn_precedent, 1);
            EnableWindow(r.btn_suivant, 1);
            EnableWindow(r.btn_annuler, 1);
            definir_texte(r.btn_suivant, "Installer");
            mettre_a_jour_bouclier_options(r);
        }
        Page::Installation => {
            EnableWindow(r.btn_precedent, 0);
            EnableWindow(r.btn_suivant, 0);
            EnableWindow(r.btn_annuler, 0);
            definir_bouclier_uac(r.btn_suivant, false);
            definir_texte(r.btn_suivant, "Installation…");
        }
        Page::Termine => {
            EnableWindow(r.btn_precedent, 0);
            EnableWindow(r.btn_suivant, 1);
            EnableWindow(r.btn_annuler, 0);
            montrer(r.btn_annuler, false);
            definir_bouclier_uac(r.btn_suivant, false);
            definir_texte(r.btn_suivant, "Terminer");
        }
    }

    InvalidateRect(r.hwnd, null(), 1);
}

unsafe fn parcourir_dossier(parent: HWND) -> Option<PathBuf> {
    let titre = vers_utf16("Choisir le dossier d'installation de Binamp");
    let mut bi: BROWSEINFOW = std::mem::zeroed();
    bi.hwndOwner = parent;
    bi.lpszTitle = titre.as_ptr();
    bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
    let pidl = SHBrowseForFolderW(&mut bi);
    if pidl.is_null() {
        return None;
    }
    let mut buf = [0u16; 1024];
    let ok = SHGetPathFromIDListW(pidl, buf.as_mut_ptr()) != 0;
    CoTaskMemFree(pidl as *const _);
    if !ok {
        return None;
    }
    let fin = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let os = OsString::from_wide(&buf[..fin]);
    Some(PathBuf::from(os))
}

/// Construit la liste des dossiers autorisés à confier au nettoyage administrateur.
/// N'inclut jamais le dossier contenant l'exécutable en cours pour éviter un verrou sur soi-même.
fn cibles_nettoyage_admin(dossier_install: &std::path::Path, inclure_reglages: bool) -> Vec<PathBuf> {
    let mut cibles = Vec::new();
    if inclure_reglages {
        if let Some(cfg) = install::dossier_reglages_utilisateur() {
            if cfg.exists() && install::chemin_autorise_nettoyage_admin(&cfg) {
                cibles.push(cfg);
            }
        }
    }
    let courant_dans_dossier = std::env::current_exe()
        .ok()
        .is_some_and(|exe| exe.starts_with(dossier_install));
    if dossier_install.exists()
        && !courant_dans_dossier
        && install::chemin_autorise_nettoyage_admin(dossier_install)
    {
        cibles.push(dossier_install.to_path_buf());
    } else {
        let packs = dossier_install.join("packs");
        if packs.exists() && install::chemin_autorise_nettoyage_admin(&packs) {
            cibles.push(packs);
        }
    }
    cibles
}

unsafe fn demarrer_installation(r: RessourcesUi, forcer_nettoyage_dossier_admin: bool) {
    let dossier_txt = lire_texte(r.edit_dossier).trim().to_string();
    let dossier = if dossier_txt.is_empty() {
        install::dossier_installation_defaut()
    } else {
        PathBuf::from(dossier_txt)
    };
    let opts = OptionsInstallation {
        dossier,
        associer_fichiers: est_coche(r.chk_assoc),
        icone_bureau: est_coche(r.chk_bureau),
        raccourci_menu: est_coche(r.chk_menu),
        inscrire_desinstallation: true,
        installer_themes: est_coche(r.chk_pack_themes),
        installer_decos: est_coche(r.chk_pack_decos),
        installer_visus: est_coche(r.chk_pack_visus),
        installer_fx: est_coche(r.chk_pack_fx),
        reinitialiser_reglages: r.anciens_reglages_detectes && est_coche(r.chk_reset_reglages),
    };
    let demander_admin = opts.reinitialiser_reglages || forcer_nettoyage_dossier_admin;

    let (statut_partage, res_partage) = match LOGIQUE.with(|c| {
        let mut g = c.borrow_mut();
        let l = g.as_mut()?;
        l.page = Page::Installation;
        l.en_cours = true;
        Some((Arc::clone(&l.statut_texte), Arc::clone(&l.resultat)))
    }) {
        Some(p) => p,
        None => return,
    };

    synchroniser_page(r, Page::Installation, true);
    SendMessageW(r.prog_bar, PBM_SETPOS, 5, 0);
    if demander_admin && !r.est_eleve {
        definir_texte(
            r.lbl_statut,
            "Autorisation administrateur demandée pour nettoyer les anciens fichiers…",
        );
    } else {
        definir_texte(r.lbl_statut, "Préparation de l'installation…");
    }

    let hwnd_val = r.hwnd as isize;
    let deja_eleve = r.est_eleve;
    thread::spawn(move || {
        let notifier = |pct: u32, msg: &str| {
            if let Ok(mut st) = statut_partage.lock() {
                *st = msg.to_string();
            }
            unsafe {
                PostMessageW(hwnd_val as HWND, WM_PROGRES, pct as WPARAM, 0);
            }
        };

        if demander_admin {
            let cibles = cibles_nettoyage_admin(&opts.dossier, opts.reinitialiser_reglages);
            if !cibles.is_empty() {
                notifier(
                    8,
                    "Nettoyage administrateur des anciens fichiers en cours…",
                );
                if let Err(err) = install::windows_impl::lancer_nettoyage_admin_uac(
                    hwnd_val as HWND,
                    &cibles,
                ) {
                    let issue = match err {
                        ErreurElevation::Annule => IssueInstallation::UacAnnule,
                        ErreurElevation::Echec(message) => IssueInstallation::Echec {
                            message,
                            peut_proposer_admin: false,
                        },
                    };
                    if let Ok(mut rr) = res_partage.lock() {
                        *rr = Some(issue);
                    }
                    unsafe {
                        PostMessageW(hwnd_val as HWND, WM_FIN_INSTALL, 0, 0);
                    }
                    return;
                }
            }
        }

        let issue = match executer_installation(&opts, |pct, msg| notifier(pct, msg)) {
            Ok(res) => IssueInstallation::Reussite(res),
            Err(message) => {
                let peut_proposer = !demander_admin
                    && !deja_eleve
                    && !cibles_nettoyage_admin(&opts.dossier, false).is_empty();
                IssueInstallation::Echec {
                    message,
                    peut_proposer_admin: peut_proposer,
                }
            }
        };
        if let Ok(mut rr) = res_partage.lock() {
            *rr = Some(issue);
        }
        unsafe {
            PostMessageW(hwnd_val as HWND, WM_FIN_INSTALL, 0, 0);
        }
    });
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(r) = obtenir_ressources() {
                let page = lire_page_et_flags().map_or(Page::Bienvenue, |(p, _, _)| p);
                let dpi = r.dpi;
                let w = s(CLIENT_W, dpi);
                let h = s(CLIENT_H, dpi);
                let h_entete = s(88, dpi);
                let h_accent = s(4, dpi);
                let y_pied = h - s(56, dpi);

                let r_fond = RECT { left: 0, top: 0, right: w, bottom: h };
                FillRect(hdc, &r_fond, r.brosse_fond);

                let r_entete = RECT { left: 0, top: 0, right: w, bottom: h_entete };
                FillRect(hdc, &r_entete, r.brosse_entete);

                let r_accent = RECT { left: 0, top: h_entete, right: w, bottom: h_entete + h_accent };
                FillRect(hdc, &r_accent, r.brosse_accent);

                let r_sep = RECT { left: 0, top: y_pied, right: w, bottom: y_pied + 1 };
                FillRect(hdc, &r_sep, r.brosse_sep);

                let r_pied = RECT { left: 0, top: y_pied + 1, right: w, bottom: h };
                FillRect(hdc, &r_pied, r.brosse_pied);

                if !r.icone.is_null() {
                    let cote = s(48, dpi);
                    DrawIconEx(
                        hdc,
                        s(20, dpi),
                        (h_entete - cote) / 2,
                        r.icone,
                        cote,
                        cote,
                        0,
                        null_mut(),
                        DI_NORMAL,
                    );
                }

                let (titre, sous_titre) = titre_entete(page);
                SetBkMode(hdc, TRANSPARENT as i32);
                let x_txt = s(84, dpi);

                let ancien = SelectObject(hdc, r.police_titre as _);
                SetTextColor(hdc, rgb(245, 246, 250));
                let t_w = vers_utf16(titre);
                let mut rt = RECT {
                    left: x_txt,
                    top: s(18, dpi),
                    right: w - s(18, dpi),
                    bottom: s(52, dpi),
                };
                DrawTextW(
                    hdc,
                    t_w.as_ptr(),
                    -1,
                    &mut rt,
                    0x0000_0020 | 0x0000_0800 | 0x0000_8000,
                );

                SelectObject(hdc, r.police_normale as _);
                SetTextColor(hdc, rgb(250, 204, 21));
                let st_w = vers_utf16(sous_titre);
                let mut rst = RECT {
                    left: x_txt,
                    top: s(52, dpi),
                    right: w - s(18, dpi),
                    bottom: s(78, dpi),
                };
                DrawTextW(hdc, st_w.as_ptr(), -1, &mut rst, 0x0000_0020 | 0x0000_0800);
                SelectObject(hdc, ancien);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            if let Some(r) = obtenir_ressources() {
                let hdc = wparam as _;
                SetBkMode(hdc, TRANSPARENT as i32);
                SetTextColor(hdc, rgb(30, 32, 38));
                return r.brosse_fond as LRESULT;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let notif = ((wparam >> 16) & 0xFFFF) as u32;
            if notif != BN_CLICKED {
                return 0;
            }
            let Some(r) = obtenir_ressources() else { return 0 };
            let Some((page, licence_acceptee, en_cours)) = lire_page_et_flags() else {
                return 0;
            };

            match id {
                ID_CHK_LICENCE => {
                    let coche = est_coche(r.chk_licence);
                    LOGIQUE.with(|c| {
                        if let Some(l) = c.borrow_mut().as_mut() {
                            l.licence_acceptee = coche;
                        }
                    });
                    if page == Page::Licence {
                        EnableWindow(r.btn_suivant, if coche { 1 } else { 0 });
                    }
                }
                ID_BTN_PARCOURIR => {
                    if let Some(dir) = parcourir_dossier(hwnd) {
                        let cible = if dir
                            .file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.eq_ignore_ascii_case("Binamp"))
                        {
                            dir
                        } else {
                            dir.join("Binamp")
                        };
                        definir_texte(r.edit_dossier, &cible.to_string_lossy());
                    }
                }
                ID_CHK_PACK_MINIMAL => {
                    if est_coche(r.chk_pack_minimal) {
                        cocher(r.chk_pack_themes, false);
                        cocher(r.chk_pack_decos, false);
                        cocher(r.chk_pack_visus, false);
                        cocher(r.chk_pack_fx, false);
                    } else {
                        cocher(r.chk_pack_themes, true);
                        cocher(r.chk_pack_decos, true);
                        cocher(r.chk_pack_visus, true);
                        cocher(r.chk_pack_fx, true);
                    }
                }
                ID_CHK_PACK_THEMES | ID_CHK_PACK_DECOS | ID_CHK_PACK_VISUS | ID_CHK_PACK_FX => {
                    let aucun = !est_coche(r.chk_pack_themes)
                        && !est_coche(r.chk_pack_decos)
                        && !est_coche(r.chk_pack_visus)
                        && !est_coche(r.chk_pack_fx);
                    cocher(r.chk_pack_minimal, aucun);
                }
                ID_CHK_RESET_REGLAGES => {
                    if page == Page::Options {
                        mettre_a_jour_bouclier_options(r);
                    }
                }
                ID_BTN_PRECEDENT => {
                    let trop_rapide = LOGIQUE.with(|c| {
                        c.borrow().as_ref().is_some_and(|l| {
                            l.anti_rebond_actif
                                && l.dernier_changement_page
                                    .is_some_and(|t| t.elapsed() < Duration::from_millis(220))
                        })
                    });
                    if trop_rapide {
                        return 0;
                    }
                    let nouvelle = match page {
                        Page::Licence => Page::Bienvenue,
                        Page::Emplacement => Page::Licence,
                        Page::Packs => Page::Emplacement,
                        Page::Options => Page::Packs,
                        autre => autre,
                    };
                    LOGIQUE.with(|c| {
                        if let Some(l) = c.borrow_mut().as_mut() {
                            l.page = nouvelle;
                            l.dernier_changement_page = Some(Instant::now());
                        }
                    });
                    synchroniser_page(r, nouvelle, licence_acceptee);
                }
                ID_BTN_SUIVANT => {
                    let trop_rapide = LOGIQUE.with(|c| {
                        c.borrow().as_ref().is_some_and(|l| {
                            l.anti_rebond_actif
                                && l.dernier_changement_page
                                    .is_some_and(|t| t.elapsed() < Duration::from_millis(220))
                        })
                    });
                    if trop_rapide && page != Page::Termine {
                        return 0;
                    }
                    match page {
                        Page::Bienvenue => {
                            LOGIQUE.with(|c| {
                                if let Some(l) = c.borrow_mut().as_mut() {
                                    l.page = Page::Licence;
                                    l.dernier_changement_page = Some(Instant::now());
                                }
                            });
                            synchroniser_page(r, Page::Licence, licence_acceptee);
                        }
                        Page::Licence => {
                            if licence_acceptee {
                                LOGIQUE.with(|c| {
                                    if let Some(l) = c.borrow_mut().as_mut() {
                                        l.page = Page::Emplacement;
                                        l.dernier_changement_page = Some(Instant::now());
                                    }
                                });
                                synchroniser_page(r, Page::Emplacement, licence_acceptee);
                            }
                        }
                        Page::Emplacement => {
                            LOGIQUE.with(|c| {
                                if let Some(l) = c.borrow_mut().as_mut() {
                                    l.page = Page::Packs;
                                    l.dernier_changement_page = Some(Instant::now());
                                }
                            });
                            synchroniser_page(r, Page::Packs, licence_acceptee);
                        }
                        Page::Packs => {
                            LOGIQUE.with(|c| {
                                if let Some(l) = c.borrow_mut().as_mut() {
                                    l.page = Page::Options;
                                    l.dernier_changement_page = Some(Instant::now());
                                }
                            });
                            synchroniser_page(r, Page::Options, licence_acceptee);
                        }
                        Page::Options => {
                            demarrer_installation(r, false);
                        }
                        Page::Termine => {
                            if est_coche(r.chk_lancer) {
                                let exe = LOGIQUE.with(|c| {
                                    c.borrow().as_ref().and_then(|l| l.exe_installe.clone())
                                });
                                if let Some(exe) = exe {
                                    install::windows_impl::lancer_binamp(&exe);
                                }
                            }
                            DestroyWindow(hwnd);
                        }
                        Page::Installation => {}
                    }
                }
                ID_BTN_ANNULER => {
                    if !en_cours {
                        DestroyWindow(hwnd);
                    }
                }
                _ => {}
            }
            0
        }
        WM_PROGRES => {
            if let Some(r) = obtenir_ressources() {
                SendMessageW(r.prog_bar, PBM_SETPOS, wparam, 0);
                let txt = LOGIQUE.with(|c| {
                    c.try_borrow()
                        .ok()
                        .and_then(|g| g.as_ref().and_then(|l| l.statut_texte.lock().ok().map(|s| s.clone())))
                });
                if let Some(txt) = txt {
                    definir_texte(r.lbl_statut, &txt);
                }
            }
            0
        }
        WM_FIN_INSTALL => {
            let Some(r) = obtenir_ressources() else { return 0 };
            let res = LOGIQUE.with(|c| {
                let mut g = c.borrow_mut();
                let l = g.as_mut()?;
                l.en_cours = false;
                l.resultat.lock().ok().and_then(|mut rr| rr.take())
            });
            match res {
                Some(IssueInstallation::Reussite(ok)) => {
                    SendMessageW(r.prog_bar, PBM_SETPOS, 100, 0);
                    LOGIQUE.with(|c| {
                        if let Some(l) = c.borrow_mut().as_mut() {
                            l.exe_installe = Some(ok.exe.clone());
                            l.page = Page::Termine;
                        }
                    });
                    let mut msg = format!(
                        "Binamp a été installé avec succès dans :\r\n{}\r\n\r\n\
                         Vous pouvez le lancer dès maintenant ou depuis le menu Démarrer.",
                        ok.exe
                            .parent()
                            .map_or_else(|| ok.exe.display().to_string(), |p| p.display().to_string())
                    );
                    if !ok.avertissements.is_empty() {
                        msg.push_str("\r\n\r\nRemarque : ");
                        msg.push_str(&ok.avertissements.join("\r\n"));
                    }
                    definir_texte(r.lbl_termine_corps, &msg);
                    synchroniser_page(r, Page::Termine, true);
                }
                Some(IssueInstallation::UacAnnule) => {
                    let msg_w = vers_utf16(
                        "L'autorisation administrateur a été annulée.\n\n\
                         Aucun ancien réglage n'a été supprimé. Vous pouvez décocher l'option \
                         de suppression des anciens réglages ou cliquer à nouveau sur « Installer » \
                         en acceptant la demande Windows.",
                    );
                    let tit_w = vers_utf16("Autorisation annulée — Binamp");
                    MessageBoxW(hwnd, msg_w.as_ptr(), tit_w.as_ptr(), MB_OK | MB_ICONINFORMATION);
                    LOGIQUE.with(|c| {
                        if let Some(l) = c.borrow_mut().as_mut() {
                            l.page = Page::Options;
                        }
                    });
                    synchroniser_page(r, Page::Options, true);
                }
                Some(IssueInstallation::Echec {
                    message,
                    peut_proposer_admin,
                }) => {
                    let mut relancer_admin = false;
                    if peut_proposer_admin {
                        let dossier_txt = lire_texte(r.edit_dossier).trim().to_string();
                        let q_w = vers_utf16(&format!(
                            "Windows a bloqué l'accès à d'anciens fichiers :\n\n{message}\n\n\
                             Voulez-vous accorder les droits administrateur uniquement pour \
                             débloquer et nettoyer l'ancien dossier d'installation ({dossier_txt}), \
                             puis relancer l'installation ?\n\
                             (Vos réglages personnels seront conservés.)"
                        ));
                        let tit_w = vers_utf16("Droits administrateur requis — Binamp");
                        relancer_admin = MessageBoxW(
                            hwnd,
                            q_w.as_ptr(),
                            tit_w.as_ptr(),
                            MB_YESNO | MB_ICONWARNING,
                        ) == IDYES;
                    } else {
                        let msg_w = vers_utf16(&format!("L'installation a échoué :\n\n{message}"));
                        let tit_w = vers_utf16("Erreur d'installation — Binamp");
                        MessageBoxW(hwnd, msg_w.as_ptr(), tit_w.as_ptr(), MB_OK | MB_ICONERROR);
                    }
                    if relancer_admin {
                        demarrer_installation(r, true);
                    } else {
                        LOGIQUE.with(|c| {
                            if let Some(l) = c.borrow_mut().as_mut() {
                                l.page = Page::Options;
                            }
                        });
                        synchroniser_page(r, Page::Options, true);
                    }
                }
                None => {}
            }
            0
        }
        WM_CLOSE => {
            let en_cours = lire_page_et_flags().is_some_and(|(_, _, e)| e);
            if !en_cours {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            LOGIQUE.with(|c| {
                let _ = c.borrow_mut().take();
            });
            if let Some(r) = RESSOURCES.with(|c| c.borrow_mut().take()) {
                DeleteObject(r.police_normale as _);
                DeleteObject(r.police_gras as _);
                DeleteObject(r.police_titre as _);
                DeleteObject(r.police_licence as _);
                DeleteObject(r.brosse_fond as _);
                DeleteObject(r.brosse_entete as _);
                DeleteObject(r.brosse_accent as _);
                DeleteObject(r.brosse_pied as _);
                DeleteObject(r.brosse_sep as _);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Lance la boîte de dialogue de désinstallation graphique Windows (nettoyage complet).
pub fn lancer_desinstallation_ui() -> i32 {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let q = vers_utf16(
            "Voulez-vous désinstaller Binamp de cet ordinateur ?\n\n\
             Les fichiers de l'application, les packs installés, les raccourcis et les \
             associations de fichiers seront supprimés.",
        );
        let titre = vers_utf16("Désinstallation de Binamp");
        if MessageBoxW(null_mut(), q.as_ptr(), titre.as_ptr(), MB_YESNO | MB_ICONQUESTION)
            != IDYES
        {
            return 0;
        }

        let mut supprimer_reglages = false;
        if install::reglages_utilisateur_existent() {
            let dossier_cfg = install::dossier_reglages_utilisateur()
                .map_or_else(|| "%APPDATA%\\binamp".to_string(), |p| p.display().to_string());
            let q_cfg = vers_utf16(&format!(
                "Des réglages et playlists utilisateur Binamp ont été détectés :\n{dossier_cfg}\n\n\
                 Voulez-vous également les supprimer pour un nettoyage complet ?"
            ));
            supprimer_reglages =
                MessageBoxW(null_mut(), q_cfg.as_ptr(), titre.as_ptr(), MB_YESNO | MB_ICONQUESTION)
                    == IDYES;
        }

        match executer_desinstallation(None, false, supprimer_reglages) {
            Ok(()) => {
                // Si les réglages utilisateur devaient être supprimés mais restent bloqués par Windows,
                // proposer une élévation administrateur ciblée en expliquant exactement pourquoi.
                if supprimer_reglages && install::reglages_utilisateur_existent() {
                    if let Some(cfg_dir) = install::dossier_reglages_utilisateur() {
                        let q_uac = vers_utf16(&format!(
                            "Windows a refusé la suppression du dossier de réglages :\n{}\n\n\
                             Voulez-vous accorder les droits administrateur uniquement pour \
                             supprimer définitivement ce dossier protégé ?",
                            cfg_dir.display()
                        ));
                        if MessageBoxW(
                            null_mut(),
                            q_uac.as_ptr(),
                            titre.as_ptr(),
                            MB_YESNO | MB_ICONWARNING,
                        ) == IDYES
                        {
                            let _ = install::windows_impl::lancer_nettoyage_admin_uac(
                                null_mut(),
                                &[cfg_dir],
                            );
                        }
                    }
                }
                let detail = if supprimer_reglages {
                    if install::reglages_utilisateur_existent() {
                        "Binamp a été désinstallé, mais certains anciens réglages restent verrouillés par Windows."
                    } else {
                        "Binamp et vos réglages utilisateur ont été complètement supprimés."
                    }
                } else {
                    "Binamp a bien été désinstallé (vos réglages personnels ont été conservés)."
                };
                let ok = vers_utf16(detail);
                MessageBoxW(null_mut(), ok.as_ptr(), titre.as_ptr(), MB_OK | MB_ICONINFORMATION);
                0
            }
            Err(err) => {
                let msg = vers_utf16(&format!("Erreur lors de la désinstallation :\n{err}"));
                MessageBoxW(null_mut(), msg.as_ptr(), titre.as_ptr(), MB_OK | MB_ICONERROR);
                1
            }
        }
    }
}

unsafe fn construire_fenetre(visible: bool) -> Option<RessourcesUi> {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let _ = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);

    let icc = INITCOMMONCONTROLSEX {
        dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_STANDARD_CLASSES | ICC_PROGRESS_CLASS,
    };
    InitCommonControlsEx(&icc);

    let hinst = GetModuleHandleW(null());
    let dpi = (GetDpiForSystem() as i32).max(96);
    let icone = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, 0, 0, LR_DEFAULTSIZE) as HICON;

    let classe = vers_utf16("BinampSetupWindowClass");
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: icone,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: classe.as_ptr(),
        hIconSm: icone,
    };
    RegisterClassExW(&wc);

    let w = s(CLIENT_W, dpi);
    let h = s(CLIENT_H, dpi);
    let style_fen = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | if visible { WS_VISIBLE } else { 0 };
    let mut r_fen = RECT { left: 0, top: 0, right: w, bottom: h };
    AdjustWindowRectExForDpi(&mut r_fen, style_fen, 0, 0, dpi as u32);
    let win_w = r_fen.right - r_fen.left;
    let win_h = r_fen.bottom - r_fen.top;
    let sw = GetSystemMetrics(SM_CXSCREEN);
    let sh = GetSystemMetrics(SM_CYSCREEN);
    let x = ((sw - win_w) / 2).max(0);
    let y = ((sh - win_h) / 2).max(0);

    let titre_fen = vers_utf16("Installation de Binamp");
    let hwnd = CreateWindowExW(
        0,
        classe.as_ptr(),
        titre_fen.as_ptr(),
        style_fen,
        x,
        y,
        win_w,
        win_h,
        null_mut(),
        null_mut(),
        hinst,
        null(),
    );
    if hwnd.is_null() {
        CoUninitialize();
        return None;
    }

    let police_normale = creer_police(10, FW_NORMAL as i32, dpi, "Segoe UI");
    let police_gras = creer_police(10, FW_SEMIBOLD as i32, dpi, "Segoe UI");
    let police_titre = creer_police(13, FW_BOLD as i32, dpi, "Segoe UI");
    let police_licence = creer_police(10, FW_NORMAL as i32, dpi, "Segoe UI");

    let brosse_fond = CreateSolidBrush(rgb(248, 248, 250));
    let brosse_entete = CreateSolidBrush(rgb(18, 20, 24));
    let brosse_accent = CreateSolidBrush(rgb(250, 204, 21));
    let brosse_pied = CreateSolidBrush(rgb(238, 239, 243));
    let brosse_sep = CreateSolidBrush(rgb(214, 216, 222));

    let m = s(28, dpi);
    let y0 = s(112, dpi);
    let cw = w - 2 * m;
    let y_btn = h - s(44, dpi);
    let bw = s(110, dpi);
    let bh = s(32, dpi);

    let btn_annuler = creer_ctrl(
        hwnd, hinst, "BUTTON", "Annuler",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32, 0,
        w - m - bw, y_btn, bw, bh, ID_BTN_ANNULER, police_normale,
    );
    let btn_suivant = creer_ctrl(
        hwnd, hinst, "BUTTON", "Suivant  >",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON as u32, 0,
        w - m - 2 * bw - s(10, dpi), y_btn, bw, bh, ID_BTN_SUIVANT, police_gras,
    );
    let btn_precedent = creer_ctrl(
        hwnd, hinst, "BUTTON", "<  Précédent",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32, 0,
        w - m - 3 * bw - s(20, dpi), y_btn, bw, bh, ID_BTN_PRECEDENT, police_normale,
    );

    let lbl_bienvenue_corps = creer_ctrl(
        hwnd, hinst, "STATIC",
        "Cet assistant va installer Binamp sur votre ordinateur.\r\n\r\n\
         Binamp est un lecteur audio natif rapide avec visualisations temps réel, \
         égaliseur et gestion de playlists, sans dépendance externe.",
        WS_CHILD | SS_LEFT, 0,
        m, y0, cw, s(110, dpi), 0, police_normale,
    );
    let lbl_bienvenue_notes = creer_ctrl(
        hwnd, hinst, "STATIC",
        "• Installation dans votre dossier utilisateur (aucun droit administrateur requis)\r\n\
         • Désinstallation propre depuis les Paramètres Windows\r\n\r\n\
         Cliquez sur « Suivant » pour lire la licence et continuer.",
        WS_CHILD | SS_LEFT, 0,
        m, y0 + s(116, dpi), cw, s(96, dpi), 0, police_normale,
    );

    let lbl_licence_intro = creer_ctrl(
        hwnd, hinst, "STATIC",
        "Veuillez lire la licence ci-dessous avant d'installer Binamp :",
        WS_CHILD | SS_LEFT, 0,
        m, y0, cw, s(24, dpi), 0, police_normale,
    );
    let edit_licence = creer_ctrl(
        hwnd, hinst, "EDIT", TEXTE_LICENCE,
        WS_CHILD | WS_BORDER | WS_VSCROLL | ES_MULTILINE as u32 | ES_READONLY as u32,
        WS_EX_CLIENTEDGE,
        m, y0 + s(30, dpi), cw, s(136, dpi), ID_EDIT_LICENCE, police_licence,
    );
    let chk_licence = creer_ctrl(
        hwnd, hinst, "BUTTON", "J'accepte les termes de la licence",
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(178, dpi), cw, s(26, dpi), ID_CHK_LICENCE, police_gras,
    );

    let install_existante = install::windows_impl::lire_dossier_installe();
    let defaut_dir = install_existante
        .clone()
        .unwrap_or_else(install::dossier_installation_defaut)
        .to_string_lossy()
        .into_owned();
    let lbl_dossier_intro = creer_ctrl(
        hwnd, hinst, "STATIC",
        "Choisissez le dossier dans lequel Binamp sera installé :",
        WS_CHILD | SS_LEFT, 0,
        m, y0, cw, s(24, dpi), 0, police_normale,
    );
    let edit_dossier = creer_ctrl(
        hwnd, hinst, "EDIT", &defaut_dir,
        WS_CHILD | WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        m, y0 + s(34, dpi), cw - s(118, dpi), s(28, dpi), ID_EDIT_DOSSIER, police_normale,
    );
    let btn_parcourir = creer_ctrl(
        hwnd, hinst, "BUTTON", "Parcourir…",
        WS_CHILD | WS_TABSTOP | BS_PUSHBUTTON as u32, 0,
        m + cw - s(108, dpi), y0 + s(33, dpi), s(108, dpi), s(30, dpi),
        ID_BTN_PARCOURIR, police_normale,
    );
    let txt_dossier_info = if install_existante.is_some() {
        "Une installation existante a été détectée : l'assistant remettra au propre le binaire, \
         les packs et les raccourcis.\r\n\
         Espace requis : environ 22 Mo (aucun droit administrateur requis)."
    } else {
        "Espace requis : environ 22 Mo.\r\n\
         Le dossier par défaut ne nécessite aucun droit administrateur."
    };
    let lbl_dossier_info = creer_ctrl(
        hwnd, hinst, "STATIC",
        txt_dossier_info,
        WS_CHILD | SS_LEFT, 0,
        m, y0 + s(82, dpi), cw, s(70, dpi), 0, police_normale,
    );

    let lbl_packs_intro = creer_ctrl(
        hwnd, hinst, "STATIC",
        "Sélectionnez les catégories de packs à installer (tout est coché par défaut) :",
        WS_CHILD | SS_LEFT, 0,
        m, y0, cw, s(22, dpi), 0, police_normale,
    );
    let txt_th = format!(
        "Pack Thèmes ({} fichiers · Golden Hi-Fi, Nothing, Kinétik, Hi-Fi, Papier…)",
        install::NB_PACK_THEMES
    );
    let chk_pack_themes = creer_ctrl(
        hwnd, hinst, "BUTTON", &txt_th,
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(28, dpi), cw, s(24, dpi), ID_CHK_PACK_THEMES, police_gras,
    );
    cocher(chk_pack_themes, true);

    let txt_dc = format!(
        "Pack Décorations ({} fichiers · platines, cassettes et disques)",
        install::NB_PACK_DECOS
    );
    let chk_pack_decos = creer_ctrl(
        hwnd, hinst, "BUTTON", &txt_dc,
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(56, dpi), cw, s(24, dpi), ID_CHK_PACK_DECOS, police_gras,
    );
    cocher(chk_pack_decos, true);

    let txt_vi = format!(
        "Pack Visualisations ({} fichiers · préréglages et habillages visu)",
        install::NB_PACK_VISUS
    );
    let chk_pack_visus = creer_ctrl(
        hwnd, hinst, "BUTTON", &txt_vi,
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(84, dpi), cw, s(24, dpi), ID_CHK_PACK_VISUS, police_gras,
    );
    cocher(chk_pack_visus, true);

    let txt_fx = format!(
        "Pack Racks FX ({} fichiers · chaînes studio et habillages FX)",
        install::NB_PACK_FX
    );
    let chk_pack_fx = creer_ctrl(
        hwnd, hinst, "BUTTON", &txt_fx,
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(112, dpi), cw, s(24, dpi), ID_CHK_PACK_FX, police_gras,
    );
    cocher(chk_pack_fx, true);

    let chk_pack_minimal = creer_ctrl(
        hwnd, hinst, "BUTTON", "Installation minimale (lecteur seul, sans packs additionnels)",
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(148, dpi), cw, s(24, dpi), ID_CHK_PACK_MINIMAL, police_normale,
    );
    cocher(chk_pack_minimal, false);

    let lbl_packs_note = creer_ctrl(
        hwnd, hinst, "STATIC",
        "Les catégories décochées sont retirées lors d'une réinstallation. Vous pourrez installer \
         d'autres thèmes, décos, visus et FX à tout moment depuis le Catalogue en ligne dans Binamp.",
        WS_CHILD | SS_LEFT, 0,
        m, y0 + s(178, dpi), cw, s(48, dpi), 0, police_normale,
    );

    let lbl_options_intro = creer_ctrl(
        hwnd, hinst, "STATIC",
        "Sélectionnez les tâches supplémentaires à effectuer :",
        WS_CHILD | SS_LEFT, 0,
        m, y0, cw, s(24, dpi), 0, police_normale,
    );
    let chk_assoc = creer_ctrl(
        hwnd, hinst, "BUTTON", "Associer les fichiers audio à Binamp",
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(32, dpi), cw, s(24, dpi), ID_CHK_ASSOC, police_gras,
    );
    cocher(chk_assoc, true);
    let lbl_assoc_detail = creer_ctrl(
        hwnd, hinst, "STATIC",
        "Formats : FLAC, MP3, WAV, OGG, OPUS, M4A, AAC, AIFF, WMA et .playlist",
        WS_CHILD | SS_LEFT, 0,
        m + s(24, dpi), y0 + s(58, dpi), cw - s(24, dpi), s(22, dpi), 0, police_normale,
    );
    let chk_bureau = creer_ctrl(
        hwnd, hinst, "BUTTON", "Créer une icône sur le Bureau",
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(90, dpi), cw, s(24, dpi), ID_CHK_BUREAU, police_normale,
    );
    cocher(chk_bureau, true);
    let chk_menu = creer_ctrl(
        hwnd, hinst, "BUTTON", "Créer un raccourci dans le menu Démarrer",
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(120, dpi), cw, s(24, dpi), ID_CHK_MENU, police_normale,
    );
    cocher(chk_menu, true);

    let anciens_reglages_detectes = install::reglages_utilisateur_existent();
    let est_eleve = install::windows_impl::est_processus_eleve();
    let chk_reset_reglages = creer_ctrl(
        hwnd, hinst, "BUTTON",
        "Supprimer les anciens réglages (demande les droits administrateur)",
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(156, dpi), cw, s(24, dpi), ID_CHK_RESET_REGLAGES, police_gras,
    );
    cocher(chk_reset_reglages, false);
    let dossier_cfg_txt = install::dossier_reglages_utilisateur()
        .map_or_else(|| "%APPDATA%\\binamp".to_string(), |p| p.display().to_string());
    let lbl_reset_reglages_detail = creer_ctrl(
        hwnd, hinst, "STATIC",
        &format!(
            "Efface les préférences, packs perso et playlists dans {dossier_cfg_txt}. \
             Les droits administrateur sont demandés au clic sur Installer uniquement pour débloquer et supprimer ces anciens fichiers."
        ),
        WS_CHILD | SS_LEFT, 0,
        m + s(24, dpi), y0 + s(182, dpi), cw - s(24, dpi), s(52, dpi), 0, police_normale,
    );

    let lbl_statut = creer_ctrl(
        hwnd, hinst, "STATIC", "Préparation…",
        WS_CHILD | SS_LEFT, 0,
        m, y0 + s(20, dpi), cw, s(26, dpi), ID_LBL_STATUT, police_normale,
    );
    let prog_bar = CreateWindowExW(
        0,
        PROGRESS_CLASSW,
        null(),
        WS_CHILD,
        m,
        y0 + s(56, dpi),
        cw,
        s(24, dpi),
        hwnd,
        ID_PROG_BAR as isize as _,
        hinst,
        null(),
    );
    SendMessageW(prog_bar, PBM_SETRANGE32, 0, 100);

    let lbl_termine_corps = creer_ctrl(
        hwnd, hinst, "STATIC", "",
        WS_CHILD | SS_LEFT, 0,
        m, y0, cw, s(156, dpi), 0, police_normale,
    );
    let chk_lancer = creer_ctrl(
        hwnd, hinst, "BUTTON", "Lancer Binamp maintenant",
        WS_CHILD | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0,
        m, y0 + s(166, dpi), cw, s(26, dpi), ID_CHK_LANCER, police_gras,
    );
    cocher(chk_lancer, true);

    let r = RessourcesUi {
        hwnd,
        dpi,
        police_normale,
        police_gras,
        police_titre,
        police_licence,
        brosse_fond,
        brosse_entete,
        brosse_accent,
        brosse_pied,
        brosse_sep,
        icone,
        btn_precedent,
        btn_suivant,
        btn_annuler,
        lbl_bienvenue_corps,
        lbl_bienvenue_notes,
        lbl_licence_intro,
        edit_licence,
        chk_licence,
        lbl_dossier_intro,
        edit_dossier,
        btn_parcourir,
        lbl_dossier_info,
        lbl_packs_intro,
        chk_pack_themes,
        chk_pack_decos,
        chk_pack_visus,
        chk_pack_fx,
        chk_pack_minimal,
        lbl_packs_note,
        lbl_options_intro,
        chk_assoc,
        lbl_assoc_detail,
        chk_bureau,
        chk_menu,
        chk_reset_reglages,
        lbl_reset_reglages_detail,
        anciens_reglages_detectes,
        est_eleve,
        lbl_statut,
        prog_bar,
        lbl_termine_corps,
        chk_lancer,
    };
    let logique = EtatLogique {
        page: Page::Bienvenue,
        licence_acceptee: false,
        en_cours: false,
        anti_rebond_actif: visible,
        dernier_changement_page: None,
        exe_installe: None,
        statut_texte: Arc::new(Mutex::new(String::new())),
        resultat: Arc::new(Mutex::new(None)),
    };
    RESSOURCES.with(|c| *c.borrow_mut() = Some(r));
    LOGIQUE.with(|c| *c.borrow_mut() = Some(logique));
    synchroniser_page(r, Page::Bienvenue, false);
    Some(r)
}

/// Lance l'assistant d'installation graphique Win32.
pub fn lancer_assistant() -> i32 {
    unsafe {
        let Some(r) = construire_fenetre(true) else {
            return 1;
        };
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(r.hwnd, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        CoUninitialize();
        0
    }
}

/// Test automatisé sans affichage : crée la fenêtre cachée et rejoue les clics Win32 sur les 4 pages
/// (Bienvenue -> Licence -> case -> Emplacement -> Options -> Précédent) pour prouver zéro crash de réentrance.
pub fn tester_navigation_cachee() -> i32 {
    unsafe {
        let Some(r) = construire_fenetre(false) else {
            return 1;
        };
        let page = || lire_page_et_flags().map(|(p, _, _)| p);
        if page() != Some(Page::Bienvenue) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 10;
        }
        // 1. Clic Suivant -> Licence
        SendMessageW(r.hwnd, WM_COMMAND, ID_BTN_SUIVANT as WPARAM, r.btn_suivant as LPARAM);
        if page() != Some(Page::Licence) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 11;
        }
        // 2. Clic Suivant sans accepter -> doit rester sur Licence
        SendMessageW(r.hwnd, WM_COMMAND, ID_BTN_SUIVANT as WPARAM, r.btn_suivant as LPARAM);
        if page() != Some(Page::Licence) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 12;
        }
        // 3. Cocher la licence + notifier -> clic Suivant -> Emplacement
        cocher(r.chk_licence, true);
        SendMessageW(r.hwnd, WM_COMMAND, ID_CHK_LICENCE as WPARAM, r.chk_licence as LPARAM);
        SendMessageW(r.hwnd, WM_COMMAND, ID_BTN_SUIVANT as WPARAM, r.btn_suivant as LPARAM);
        if page() != Some(Page::Emplacement) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 13;
        }
        // 4. Clic Suivant -> Packs (tous cochés par défaut)
        SendMessageW(r.hwnd, WM_COMMAND, ID_BTN_SUIVANT as WPARAM, r.btn_suivant as LPARAM);
        if page() != Some(Page::Packs)
            || !est_coche(r.chk_pack_themes)
            || !est_coche(r.chk_pack_decos)
            || !est_coche(r.chk_pack_visus)
            || !est_coche(r.chk_pack_fx)
            || est_coche(r.chk_pack_minimal)
        {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 14;
        }
        // 5. Bascule Installation minimale -> décoche les 4 packs, puis recocher Thèmes décoche Minimal
        cocher(r.chk_pack_minimal, true);
        SendMessageW(r.hwnd, WM_COMMAND, ID_CHK_PACK_MINIMAL as WPARAM, r.chk_pack_minimal as LPARAM);
        if est_coche(r.chk_pack_themes) || est_coche(r.chk_pack_fx) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 15;
        }
        cocher(r.chk_pack_themes, true);
        SendMessageW(r.hwnd, WM_COMMAND, ID_CHK_PACK_THEMES as WPARAM, r.chk_pack_themes as LPARAM);
        if est_coche(r.chk_pack_minimal) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 16;
        }
        // 6. Clic Suivant -> Options -> cocher/décocher reset réglages -> Précédent -> Packs -> Précédent -> Emplacement
        SendMessageW(r.hwnd, WM_COMMAND, ID_BTN_SUIVANT as WPARAM, r.btn_suivant as LPARAM);
        if page() != Some(Page::Options) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 17;
        }
        cocher(r.chk_reset_reglages, true);
        SendMessageW(
            r.hwnd,
            WM_COMMAND,
            ID_CHK_RESET_REGLAGES as WPARAM,
            r.chk_reset_reglages as LPARAM,
        );
        cocher(r.chk_reset_reglages, false);
        SendMessageW(
            r.hwnd,
            WM_COMMAND,
            ID_CHK_RESET_REGLAGES as WPARAM,
            r.chk_reset_reglages as LPARAM,
        );
        SendMessageW(r.hwnd, WM_COMMAND, ID_BTN_PRECEDENT as WPARAM, r.btn_precedent as LPARAM);
        if page() != Some(Page::Packs) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 18;
        }
        SendMessageW(r.hwnd, WM_COMMAND, ID_BTN_PRECEDENT as WPARAM, r.btn_precedent as LPARAM);
        if page() != Some(Page::Emplacement) {
            DestroyWindow(r.hwnd);
            CoUninitialize();
            return 19;
        }
        DestroyWindow(r.hwnd);
        CoUninitialize();
        0
    }
}
