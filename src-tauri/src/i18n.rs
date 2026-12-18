//! The app's languages and the text the native side shows: the menu bar,
//! window titles, file dialogs, the "finished" notification and the error
//! messages commands return. The web interface has its own strings in
//! `ui/locales/`; both lists of languages must match (`npm test` checks).
//!
//! Every language is a complete [`Texts`], so a missing string is a compile
//! error. Placeholders such as `{n}` are filled in with [`fill`]. Menu items
//! follow each platform's own wording, which is why a few strings differ
//! between macOS and Windows.

use std::sync::atomic::{AtomicUsize, Ordering};
use sw3_images::problem::{Problem, Protected};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    Da,
    De,
    #[default]
    En,
    Es,
    Fr,
    It,
    Nl,
    Nb,
    PtBr,
    Sv,
}

impl Lang {
    pub const ALL: [Lang; 10] =
        [Lang::Da, Lang::De, Lang::En, Lang::Es, Lang::Fr, Lang::It, Lang::Nl, Lang::Nb, Lang::PtBr, Lang::Sv];

    /// BCP 47 tag, as stored in settings.json and used by the web interface.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Da => "da",
            Lang::De => "de",
            Lang::En => "en",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::It => "it",
            Lang::Nl => "nl",
            Lang::Nb => "nb",
            Lang::PtBr => "pt-BR",
            Lang::Sv => "sv",
        }
    }

    /// Only the languages above are accepted; anything else is `None`.
    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Lang::Da => &DA,
            Lang::De => &DE,
            Lang::En => &EN,
            Lang::Es => &ES,
            Lang::Fr => &FR,
            Lang::It => &IT,
            Lang::Nl => &NL,
            Lang::Nb => &NB,
            Lang::PtBr => &PT_BR,
            Lang::Sv => &SV,
        }
    }
}

/// The language in use. App-wide: set at startup from the settings and
/// whenever the user picks another language.
static CURRENT: AtomicUsize = AtomicUsize::new(usize::MAX);

pub fn current() -> Lang {
    Lang::ALL.get(CURRENT.load(Ordering::Relaxed)).copied().unwrap_or_default()
}

pub fn set_current(lang: Lang) {
    let index = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(usize::MAX);
    CURRENT.store(index, Ordering::Relaxed);
}

/// The texts of the language in use.
pub fn texts() -> &'static Texts {
    current().texts()
}

/// Replace `{name}` placeholders.
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// A message that depends on a count: "1 image" / "2 images".
pub struct Plural {
    pub one: &'static str,
    pub other: &'static str,
}

pub struct Texts {
    // Menu bar. `about` and `licenses` are also the titles of those windows.
    pub menu_file: &'static str,
    pub menu_edit: &'static str,
    pub menu_window: &'static str,
    pub menu_help: &'static str,
    pub about: &'static str,
    pub check_updates: &'static str,
    pub settings: &'static str,
    pub add_images: &'static str,
    pub open_folder: &'static str,
    pub website: &'static str,
    pub on_github: &'static str,
    pub licenses: &'static str,
    pub services: &'static str,
    pub hide: &'static str,
    pub hide_others: &'static str,
    pub show_all: &'static str,
    pub quit: &'static str,
    pub undo: &'static str,
    pub redo: &'static str,
    pub cut: &'static str,
    pub copy: &'static str,
    pub paste: &'static str,
    pub select_all: &'static str,
    pub minimize: &'static str,
    pub zoom: &'static str,
    pub fullscreen: &'static str,
    pub close_window: &'static str,

    // File dialogs
    pub pick_images: &'static str,
    pub images_filter: &'static str,
    pub pick_folder: &'static str,

    // "Finished" notification
    pub compressed: Plural,
    /// `{before}`, `{after}`, `{pct}`
    pub smaller: &'static str,
    pub failed: Plural,

    // Numbers
    pub decimal: char,
    pub kb: &'static str,
    pub mb: &'static str,
    pub gb: &'static str,
    /// French and Brazilian Portuguese say "0 image", not "0 images".
    pub zero_is_singular: bool,

    // Errors returned by commands. `{error}` is the system's own message.
    pub output_folder: &'static str,
    pub settings_not_saved: &'static str,
    pub max_width: &'static str,
    pub no_images: &'static str,
    pub batch_running: &'static str,
    pub unknown_image: &'static str,
    pub update_offline: &'static str,
    pub update_check_failed: &'static str,
    pub update_busy: &'static str,
    pub no_update: &'static str,
    pub update_install_failed: &'static str,
    pub codec_crashed: &'static str,
    pub save_failed: &'static str,

    // Why an image failed (see sw3_images::problem)
    pub file_not_found: &'static str,
    pub file_missing: &'static str,
    pub not_a_file: &'static str,
    pub file_empty: &'static str,
    /// `{limit}` in MB
    pub file_too_large: &'static str,
    pub not_an_image: &'static str,
    pub no_dimensions: &'static str,
    /// `{megapixels}`, `{max}`
    pub too_many_pixels: &'static str,
    /// `{kind}` is one of the three below
    pub cant_transform: &'static str,
    pub animated_png: &'static str,
    pub animated_webp: &'static str,
    pub cmyk_jpeg: &'static str,
    pub undecodable: &'static str,
}

impl Texts {
    pub fn plural(&self, p: &Plural, n: u64) -> String {
        let one = n == 1 || (n == 0 && self.zero_is_singular);
        fill(if one { p.one } else { p.other }, &[("n", &n.to_string())])
    }

    /// One decimal, with this language's decimal separator.
    fn decimal1(&self, x: f64) -> String {
        format!("{x:.1}").replace('.', &self.decimal.to_string())
    }

    /// Decimal units, matching the UI (and Finder).
    pub fn bytes(&self, b: u64) -> String {
        let b = b as f64;
        if b >= 1e9 {
            format!("{} {}", self.decimal1(b / 1e9), self.gb)
        } else if b >= 1e7 {
            format!("{:.0} {}", b / 1e6, self.mb)
        } else if b >= 1e6 {
            format!("{} {}", self.decimal1(b / 1e6), self.mb)
        } else {
            format!("{:.0} {}", (b / 1e3).max(1.0), self.kb)
        }
    }

    pub fn problem(&self, p: Problem) -> String {
        match p {
            Problem::FileNotFound => self.file_not_found.into(),
            Problem::FileMissing => self.file_missing.into(),
            Problem::NotAFile => self.not_a_file.into(),
            Problem::EmptyFile => self.file_empty.into(),
            Problem::FileTooLarge { limit_mb } => fill(self.file_too_large, &[("limit", &limit_mb.to_string())]),
            Problem::NotAnImage => self.not_an_image.into(),
            Problem::NoDimensions => self.no_dimensions.into(),
            Problem::TooManyPixels { megapixels, max } => {
                fill(self.too_many_pixels, &[("megapixels", &megapixels.to_string()), ("max", &max.to_string())])
            }
            Problem::CantTransform(kind) => {
                let kind = match kind {
                    Protected::AnimatedPng => self.animated_png,
                    Protected::AnimatedWebp => self.animated_webp,
                    Protected::CmykJpeg => self.cmyk_jpeg,
                };
                fill(self.cant_transform, &[("kind", kind)])
            }
            Problem::Undecodable => self.undecodable.into(),
        }
    }
}

const MAC: bool = cfg!(target_os = "macos");
const WINDOWS: bool = cfg!(windows);

// English keeps the menu library's own labels, including the Windows access
// keys (&) that macOS strips.
static EN: Texts = Texts {
    menu_file: "File",
    menu_edit: "Edit",
    menu_window: "Window",
    menu_help: "Help",
    about: "About SW3 Images",
    check_updates: "Check for Updates…",
    settings: "Settings…",
    add_images: "Add Images…",
    open_folder: "Open Output Folder",
    website: "Sustainable WWW Website",
    on_github: "SW3 Images on GitHub",
    licenses: "Open-Source Licenses",
    services: "Services",
    hide: "Hide SW3 Images",
    hide_others: "Hide Others",
    show_all: "Show All",
    quit: if WINDOWS { "&Exit" } else { "Quit SW3 Images" },
    undo: "Undo",
    redo: "Redo",
    cut: "Cu&t",
    copy: "&Copy",
    paste: "&Paste",
    select_all: "Select &All",
    minimize: "&Minimize",
    zoom: "Zoom",
    fullscreen: "Toggle Full Screen",
    close_window: if WINDOWS { "Close" } else { "C&lose Window" },
    pick_images: "Add images",
    images_filter: "Images",
    pick_folder: "Save compressed images to",
    compressed: Plural { one: "{n} image compressed", other: "{n} images compressed" },
    smaller: "{before} → {after} · {pct}% smaller",
    failed: Plural { one: "{n} failed", other: "{n} failed" },
    decimal: '.',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: false,
    output_folder: "Could not create the output folder: {error}",
    settings_not_saved: "Your settings couldn't be saved: {error}",
    max_width: "Max width must be between 16 and 8192 px",
    no_images: "No images to compress",
    batch_running: "A batch is already running",
    unknown_image: "Unknown image",
    update_offline: "Couldn't reach GitHub to check for updates — check your internet connection.",
    update_check_failed: "Couldn't check for updates: {error}",
    update_busy: "Finish or stop the current batch before updating",
    no_update: "No update available",
    update_install_failed: "The update couldn't be installed: {error}",
    codec_crashed: "The image could not be processed (codec crashed)",
    save_failed: "Could not save to the output folder: {error}",
    file_not_found: "File not found",
    file_missing: "File not found — was it moved or deleted?",
    not_a_file: "Not a file",
    file_empty: "File is empty",
    file_too_large: "File is over the {limit} MB limit",
    not_an_image: "Not a JPG, PNG or WEBP image",
    no_dimensions: "Could not read image dimensions",
    too_many_pixels: "Image is too large ({megapixels} megapixels; the maximum is {max})",
    cant_transform: "{kind} files can't be resized or converted without losing quality — this one was left out",
    animated_png: "Animated PNG",
    animated_webp: "Animated WebP",
    cmyk_jpeg: "CMYK JPEG",
    undecodable: "Could not decode image",
};

static DA: Texts = Texts {
    menu_file: if MAC { "Arkiv" } else { "Filer" },
    menu_edit: "Rediger",
    menu_window: "Vindue",
    menu_help: "Hjælp",
    about: "Om SW3 Images",
    check_updates: "Søg efter opdateringer…",
    settings: "Indstillinger…",
    add_images: "Tilføj billeder…",
    open_folder: "Åbn destinationsmappe",
    website: "Sustainable WWW's hjemmeside",
    on_github: "SW3 Images på GitHub",
    licenses: "Open source-licenser",
    services: "Tjenester",
    hide: "Skjul SW3 Images",
    hide_others: "Skjul andre",
    show_all: "Vis alle",
    quit: if WINDOWS { "Afslut" } else { "Slut SW3 Images" },
    undo: "Fortryd",
    redo: "Gentag",
    cut: "Klip",
    copy: "Kopiér",
    paste: "Sæt ind",
    select_all: if MAC { "Vælg alt" } else { "Markér alt" },
    minimize: "Minimer",
    zoom: "Zoom",
    fullscreen: "Fuld skærm",
    close_window: if WINDOWS { "Luk" } else { "Luk vindue" },
    pick_images: "Tilføj billeder",
    images_filter: "Billeder",
    pick_folder: "Gem komprimerede billeder i",
    compressed: Plural { one: "{n} billede komprimeret", other: "{n} billeder komprimeret" },
    smaller: "{before} → {after} · {pct}\u{a0}% mindre",
    failed: Plural { one: "{n} mislykkedes", other: "{n} mislykkedes" },
    decimal: ',',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: false,
    output_folder: "Destinationsmappen kunne ikke oprettes: {error}",
    settings_not_saved: "Dine indstillinger kunne ikke gemmes: {error}",
    max_width: "Maks. bredde skal være mellem 16 og 8192 px",
    no_images: "Der er ingen billeder at komprimere",
    batch_running: "Der komprimeres allerede billeder",
    unknown_image: "Ukendt billede",
    update_offline: "Kunne ikke få forbindelse til GitHub for at søge efter opdateringer – tjek din internetforbindelse.",
    update_check_failed: "Kunne ikke søge efter opdateringer: {error}",
    update_busy: "Vent, til billederne er færdige, eller stop komprimeringen, før du opdaterer",
    no_update: "Der er ingen opdatering",
    update_install_failed: "Opdateringen kunne ikke installeres: {error}",
    codec_crashed: "Billedet kunne ikke behandles (codec-fejl)",
    save_failed: "Kunne ikke gemme i destinationsmappen: {error}",
    file_not_found: "Filen blev ikke fundet",
    file_missing: "Filen blev ikke fundet – er den blevet flyttet eller slettet?",
    not_a_file: "Ikke en fil",
    file_empty: "Filen er tom",
    file_too_large: "Filen er større end grænsen på {limit} MB",
    not_an_image: "Ikke et JPG-, PNG- eller WEBP-billede",
    no_dimensions: "Billedets mål kunne ikke læses",
    too_many_pixels: "Billedet er for stort ({megapixels} megapixel; højst {max})",
    cant_transform: "{kind} kan ikke skaleres eller konverteres uden kvalitetstab, så dette billede blev sprunget over",
    animated_png: "Animerede PNG-filer",
    animated_webp: "Animerede WebP-filer",
    cmyk_jpeg: "CMYK-JPEG-filer",
    undecodable: "Billedet kunne ikke afkodes",
};

static DE: Texts = Texts {
    menu_file: if MAC { "Ablage" } else { "Datei" },
    menu_edit: "Bearbeiten",
    menu_window: "Fenster",
    menu_help: "Hilfe",
    about: "Über SW3 Images",
    check_updates: "Nach Updates suchen…",
    settings: "Einstellungen…",
    add_images: "Bilder hinzufügen…",
    open_folder: "Zielordner öffnen",
    website: "Website von Sustainable WWW",
    on_github: "SW3 Images auf GitHub",
    licenses: "Open-Source-Lizenzen",
    services: "Dienste",
    hide: "SW3 Images ausblenden",
    hide_others: "Andere ausblenden",
    show_all: "Alle einblenden",
    quit: if WINDOWS { "Beenden" } else { "SW3 Images beenden" },
    undo: if MAC { "Widerrufen" } else { "Rückgängig" },
    redo: "Wiederholen",
    cut: "Ausschneiden",
    copy: "Kopieren",
    paste: if MAC { "Einsetzen" } else { "Einfügen" },
    select_all: if MAC { "Alles auswählen" } else { "Alles markieren" },
    minimize: "Im Dock ablegen",
    zoom: "Zoomen",
    fullscreen: "Vollbild",
    close_window: if WINDOWS { "Schließen" } else { "Fenster schließen" },
    pick_images: "Bilder hinzufügen",
    images_filter: "Bilder",
    pick_folder: "Komprimierte Bilder speichern in",
    compressed: Plural { one: "{n} Bild komprimiert", other: "{n} Bilder komprimiert" },
    smaller: "{before} → {after} · {pct}\u{a0}% kleiner",
    failed: Plural { one: "{n} fehlgeschlagen", other: "{n} fehlgeschlagen" },
    decimal: ',',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: false,
    output_folder: "Der Zielordner konnte nicht erstellt werden: {error}",
    settings_not_saved: "Deine Einstellungen konnten nicht gespeichert werden: {error}",
    max_width: "Die maximale Breite muss zwischen 16 und 8192 px liegen",
    no_images: "Keine Bilder zum Komprimieren",
    batch_running: "Es läuft bereits eine Komprimierung",
    unknown_image: "Unbekanntes Bild",
    update_offline: "GitHub ist nicht erreichbar, daher konnte nicht nach Updates gesucht werden – prüfe deine Internetverbindung.",
    update_check_failed: "Die Suche nach Updates ist fehlgeschlagen: {error}",
    update_busy: "Warte, bis die Bilder fertig sind, oder stoppe die Komprimierung, bevor du aktualisierst",
    no_update: "Kein Update verfügbar",
    update_install_failed: "Das Update konnte nicht installiert werden: {error}",
    codec_crashed: "Das Bild konnte nicht verarbeitet werden (Codec abgestürzt)",
    save_failed: "Speichern im Zielordner fehlgeschlagen: {error}",
    file_not_found: "Datei nicht gefunden",
    file_missing: "Datei nicht gefunden – wurde sie verschoben oder gelöscht?",
    not_a_file: "Keine Datei",
    file_empty: "Die Datei ist leer",
    file_too_large: "Die Datei überschreitet das Limit von {limit} MB",
    not_an_image: "Kein JPG-, PNG- oder WEBP-Bild",
    no_dimensions: "Die Bildabmessungen konnten nicht gelesen werden",
    too_many_pixels: "Das Bild ist zu groß ({megapixels} Megapixel; maximal {max})",
    cant_transform: "{kind} lassen sich nicht ohne Qualitätsverlust skalieren oder umwandeln – dieses Bild wurde übersprungen",
    animated_png: "Animierte PNG-Dateien",
    animated_webp: "Animierte WebP-Dateien",
    cmyk_jpeg: "CMYK-JPEG-Dateien",
    undecodable: "Das Bild konnte nicht dekodiert werden",
};

static ES: Texts = Texts {
    menu_file: "Archivo",
    menu_edit: "Edición",
    menu_window: "Ventana",
    menu_help: "Ayuda",
    about: "Acerca de SW3 Images",
    check_updates: "Buscar actualizaciones…",
    settings: "Ajustes…",
    add_images: "Añadir imágenes…",
    open_folder: "Abrir la carpeta de destino",
    website: "Sitio web de Sustainable WWW",
    on_github: "SW3 Images en GitHub",
    licenses: "Licencias de código abierto",
    services: "Servicios",
    hide: "Ocultar SW3 Images",
    hide_others: "Ocultar otros",
    show_all: "Mostrar todo",
    quit: if WINDOWS { "Salir" } else { "Salir de SW3 Images" },
    undo: "Deshacer",
    redo: "Rehacer",
    cut: "Cortar",
    copy: "Copiar",
    paste: "Pegar",
    select_all: "Seleccionar todo",
    minimize: "Minimizar",
    zoom: "Zoom",
    fullscreen: "Pantalla completa",
    close_window: if WINDOWS { "Cerrar" } else { "Cerrar ventana" },
    pick_images: "Añadir imágenes",
    images_filter: "Imágenes",
    pick_folder: "Guardar las imágenes comprimidas en",
    compressed: Plural { one: "{n} imagen comprimida", other: "{n} imágenes comprimidas" },
    smaller: "{before} → {after} · {pct}\u{a0}% menos",
    failed: Plural { one: "{n} falló", other: "{n} fallaron" },
    decimal: ',',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: false,
    output_folder: "No se pudo crear la carpeta de destino: {error}",
    settings_not_saved: "No se pudieron guardar tus ajustes: {error}",
    max_width: "El ancho máximo debe estar entre 16 y 8192 px",
    no_images: "No hay imágenes para comprimir",
    batch_running: "Ya hay una compresión en curso",
    unknown_image: "Imagen desconocida",
    update_offline: "No se pudo conectar con GitHub para buscar actualizaciones. Revisa tu conexión a internet.",
    update_check_failed: "No se pudieron buscar actualizaciones: {error}",
    update_busy: "Espera a que terminen las imágenes o detén la compresión antes de actualizar",
    no_update: "No hay ninguna actualización disponible",
    update_install_failed: "No se pudo instalar la actualización: {error}",
    codec_crashed: "No se pudo procesar la imagen (falló el códec)",
    save_failed: "No se pudo guardar en la carpeta de destino: {error}",
    file_not_found: "No se encontró el archivo",
    file_missing: "No se encontró el archivo. ¿Se movió o se eliminó?",
    not_a_file: "No es un archivo",
    file_empty: "El archivo está vacío",
    file_too_large: "El archivo supera el límite de {limit} MB",
    not_an_image: "No es una imagen JPG, PNG ni WEBP",
    no_dimensions: "No se pudieron leer las dimensiones de la imagen",
    too_many_pixels: "La imagen es demasiado grande ({megapixels} megapíxeles; el máximo es {max})",
    cant_transform: "{kind} no se pueden redimensionar ni convertir sin perder calidad, así que esta imagen se omitió",
    animated_png: "Los PNG animados",
    animated_webp: "Los WebP animados",
    cmyk_jpeg: "Los JPEG CMYK",
    undecodable: "No se pudo decodificar la imagen",
};

static FR: Texts = Texts {
    menu_file: "Fichier",
    menu_edit: "Édition",
    menu_window: "Fenêtre",
    menu_help: "Aide",
    about: "À propos de SW3 Images",
    check_updates: "Rechercher des mises à jour…",
    settings: "Paramètres…",
    add_images: "Ajouter des images…",
    open_folder: "Ouvrir le dossier de destination",
    website: "Site web de Sustainable WWW",
    on_github: "SW3 Images sur GitHub",
    licenses: "Licences open source",
    services: "Services",
    hide: "Masquer SW3 Images",
    hide_others: "Masquer les autres",
    show_all: "Tout afficher",
    quit: if WINDOWS { "Quitter" } else { "Quitter SW3 Images" },
    undo: "Annuler",
    redo: "Rétablir",
    cut: "Couper",
    copy: "Copier",
    paste: "Coller",
    select_all: "Tout sélectionner",
    minimize: "Placer dans le Dock",
    zoom: "Réduire/agrandir",
    fullscreen: "Plein écran",
    close_window: if WINDOWS { "Fermer" } else { "Fermer la fenêtre" },
    pick_images: "Ajouter des images",
    images_filter: "Images",
    pick_folder: "Enregistrer les images compressées dans",
    compressed: Plural { one: "{n} image compressée", other: "{n} images compressées" },
    smaller: "{before} → {after} · {pct}\u{a0}% de moins",
    failed: Plural { one: "{n} échec", other: "{n} échecs" },
    decimal: ',',
    kb: "Ko",
    mb: "Mo",
    gb: "Go",
    zero_is_singular: true,
    output_folder: "Impossible de créer le dossier de destination\u{a0}: {error}",
    settings_not_saved: "Impossible d’enregistrer vos paramètres\u{a0}: {error}",
    max_width: "La largeur maximale doit être comprise entre 16 et 8192 px",
    no_images: "Aucune image à compresser",
    batch_running: "Une compression est déjà en cours",
    unknown_image: "Image inconnue",
    update_offline: "Impossible de joindre GitHub pour rechercher des mises à jour. Vérifiez votre connexion Internet.",
    update_check_failed: "Impossible de rechercher des mises à jour\u{a0}: {error}",
    update_busy: "Attendez la fin de la compression ou arrêtez-la avant de mettre à jour",
    no_update: "Aucune mise à jour disponible",
    update_install_failed: "Impossible d’installer la mise à jour\u{a0}: {error}",
    codec_crashed: "Impossible de traiter l’image (plantage du codec)",
    save_failed: "Impossible d’enregistrer dans le dossier de destination\u{a0}: {error}",
    file_not_found: "Fichier introuvable",
    file_missing: "Fichier introuvable. A-t-il été déplacé ou supprimé\u{a0}?",
    not_a_file: "Ce n’est pas un fichier",
    file_empty: "Le fichier est vide",
    file_too_large: "Le fichier dépasse la limite de {limit}\u{a0}Mo",
    not_an_image: "Ce n’est pas une image JPG, PNG ou WEBP",
    no_dimensions: "Impossible de lire les dimensions de l’image",
    too_many_pixels: "L’image est trop grande ({megapixels}\u{a0}mégapixels\u{a0}; maximum {max})",
    cant_transform: "{kind} ne peuvent pas être redimensionnés ni convertis sans perte de qualité\u{a0}: cette image a été ignorée",
    animated_png: "Les PNG animés",
    animated_webp: "Les WebP animés",
    cmyk_jpeg: "Les JPEG CMJN",
    undecodable: "Impossible de décoder l’image",
};

static IT: Texts = Texts {
    menu_file: "File",
    menu_edit: "Modifica",
    menu_window: "Finestra",
    menu_help: "Aiuto",
    about: "Informazioni su SW3 Images",
    check_updates: "Controlla aggiornamenti…",
    settings: "Impostazioni…",
    add_images: "Aggiungi immagini…",
    open_folder: "Apri la cartella di destinazione",
    website: "Sito web di Sustainable WWW",
    on_github: "SW3 Images su GitHub",
    licenses: "Licenze open source",
    services: "Servizi",
    hide: "Nascondi SW3 Images",
    hide_others: "Nascondi altre",
    show_all: "Mostra tutte",
    quit: if WINDOWS { "Esci" } else { "Esci da SW3 Images" },
    undo: "Annulla",
    redo: "Ripristina",
    cut: "Taglia",
    copy: "Copia",
    paste: "Incolla",
    select_all: "Seleziona tutto",
    minimize: "Contrai",
    zoom: "Ridimensiona",
    fullscreen: "Schermo intero",
    close_window: if WINDOWS { "Chiudi" } else { "Chiudi finestra" },
    pick_images: "Aggiungi immagini",
    images_filter: "Immagini",
    pick_folder: "Salva le immagini compresse in",
    compressed: Plural { one: "{n} immagine compressa", other: "{n} immagini compresse" },
    smaller: "{before} → {after} · {pct}% in meno",
    failed: Plural { one: "{n} non riuscita", other: "{n} non riuscite" },
    decimal: ',',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: false,
    output_folder: "Impossibile creare la cartella di destinazione: {error}",
    settings_not_saved: "Impossibile salvare le impostazioni: {error}",
    max_width: "La larghezza massima deve essere compresa tra 16 e 8192 px",
    no_images: "Nessuna immagine da comprimere",
    batch_running: "È già in corso una compressione",
    unknown_image: "Immagine sconosciuta",
    update_offline: "Impossibile raggiungere GitHub per controllare gli aggiornamenti. Verifica la connessione a internet.",
    update_check_failed: "Impossibile controllare gli aggiornamenti: {error}",
    update_busy: "Attendi che le immagini siano pronte o interrompi la compressione prima di aggiornare",
    no_update: "Nessun aggiornamento disponibile",
    update_install_failed: "Impossibile installare l’aggiornamento: {error}",
    codec_crashed: "Impossibile elaborare l’immagine (errore del codec)",
    save_failed: "Impossibile salvare nella cartella di destinazione: {error}",
    file_not_found: "File non trovato",
    file_missing: "File non trovato: è stato spostato o eliminato?",
    not_a_file: "Non è un file",
    file_empty: "Il file è vuoto",
    file_too_large: "Il file supera il limite di {limit} MB",
    not_an_image: "Non è un’immagine JPG, PNG o WEBP",
    no_dimensions: "Impossibile leggere le dimensioni dell’immagine",
    too_many_pixels: "L’immagine è troppo grande ({megapixels} megapixel; il massimo è {max})",
    cant_transform: "{kind} non possono essere ridimensionati né convertiti senza perdere qualità, quindi questa immagine è stata saltata",
    animated_png: "I PNG animati",
    animated_webp: "I WebP animati",
    cmyk_jpeg: "I JPEG CMYK",
    undecodable: "Impossibile decodificare l’immagine",
};

static NL: Texts = Texts {
    menu_file: if MAC { "Archief" } else { "Bestand" },
    menu_edit: if MAC { "Wijzig" } else { "Bewerken" },
    menu_window: "Venster",
    menu_help: "Help",
    about: "Over SW3 Images",
    check_updates: "Zoeken naar updates…",
    settings: "Instellingen…",
    add_images: "Afbeeldingen toevoegen…",
    open_folder: "Doelmap openen",
    website: "Website van Sustainable WWW",
    on_github: "SW3 Images op GitHub",
    licenses: "Opensourcelicenties",
    services: "Voorzieningen",
    hide: "Verberg SW3 Images",
    hide_others: "Verberg andere",
    show_all: "Toon alles",
    quit: if WINDOWS { "Afsluiten" } else { "Stop SW3 Images" },
    undo: if MAC { "Herstel" } else { "Ongedaan maken" },
    redo: "Opnieuw",
    cut: if MAC { "Knip" } else { "Knippen" },
    copy: if MAC { "Kopieer" } else { "Kopiëren" },
    paste: if MAC { "Plak" } else { "Plakken" },
    select_all: if MAC { "Selecteer alles" } else { "Alles selecteren" },
    minimize: "Minimaliseer",
    zoom: "Zoom",
    fullscreen: "Volledig scherm",
    close_window: if WINDOWS { "Sluiten" } else { "Sluit venster" },
    pick_images: "Afbeeldingen toevoegen",
    images_filter: "Afbeeldingen",
    pick_folder: "Gecomprimeerde afbeeldingen opslaan in",
    compressed: Plural { one: "{n} afbeelding gecomprimeerd", other: "{n} afbeeldingen gecomprimeerd" },
    smaller: "{before} → {after} · {pct}% kleiner",
    failed: Plural { one: "{n} mislukt", other: "{n} mislukt" },
    decimal: ',',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: false,
    output_folder: "Kan de doelmap niet maken: {error}",
    settings_not_saved: "Je instellingen kunnen niet worden opgeslagen: {error}",
    max_width: "De maximale breedte moet tussen 16 en 8192 px liggen",
    no_images: "Geen afbeeldingen om te comprimeren",
    batch_running: "Er loopt al een compressie",
    unknown_image: "Onbekende afbeelding",
    update_offline: "Kan GitHub niet bereiken om op updates te controleren. Controleer je internetverbinding.",
    update_check_failed: "Kan niet controleren op updates: {error}",
    update_busy: "Wacht tot de afbeeldingen klaar zijn of stop het comprimeren voordat je bijwerkt",
    no_update: "Geen update beschikbaar",
    update_install_failed: "De update kan niet worden geïnstalleerd: {error}",
    codec_crashed: "Kan de afbeelding niet verwerken (codec gecrasht)",
    save_failed: "Kan niet opslaan in de doelmap: {error}",
    file_not_found: "Bestand niet gevonden",
    file_missing: "Bestand niet gevonden. Is het verplaatst of verwijderd?",
    not_a_file: "Geen bestand",
    file_empty: "Het bestand is leeg",
    file_too_large: "Het bestand is groter dan de limiet van {limit} MB",
    not_an_image: "Geen JPG-, PNG- of WEBP-afbeelding",
    no_dimensions: "Kan de afmetingen van de afbeelding niet lezen",
    too_many_pixels: "De afbeelding is te groot ({megapixels} megapixel; maximaal {max})",
    cant_transform: "{kind} kunnen niet zonder kwaliteitsverlies worden geschaald of omgezet, dus deze afbeelding is overgeslagen",
    animated_png: "Geanimeerde PNG-bestanden",
    animated_webp: "Geanimeerde WebP-bestanden",
    cmyk_jpeg: "CMYK-JPEG-bestanden",
    undecodable: "Kan de afbeelding niet decoderen",
};

static NB: Texts = Texts {
    menu_file: if MAC { "Arkiv" } else { "Fil" },
    menu_edit: "Rediger",
    menu_window: "Vindu",
    menu_help: "Hjelp",
    about: "Om SW3 Images",
    check_updates: "Se etter oppdateringer…",
    settings: "Innstillinger…",
    add_images: "Legg til bilder…",
    open_folder: "Åpne målmappen",
    website: "Nettstedet til Sustainable WWW",
    on_github: "SW3 Images på GitHub",
    licenses: "Lisenser for åpen kildekode",
    services: "Tjenester",
    hide: "Skjul SW3 Images",
    hide_others: "Skjul andre",
    show_all: "Vis alle",
    quit: if WINDOWS { "Avslutt" } else { "Avslutt SW3 Images" },
    undo: "Angre",
    redo: "Gjør om",
    cut: "Klipp ut",
    copy: "Kopier",
    paste: "Lim inn",
    select_all: "Merk alt",
    minimize: "Minimer",
    zoom: "Zoom",
    fullscreen: "Fullskjerm",
    close_window: if WINDOWS { "Lukk" } else { "Lukk vindu" },
    pick_images: "Legg til bilder",
    images_filter: "Bilder",
    pick_folder: "Lagre komprimerte bilder i",
    compressed: Plural { one: "{n} bilde komprimert", other: "{n} bilder komprimert" },
    smaller: "{before} → {after} · {pct}\u{a0}% mindre",
    failed: Plural { one: "{n} mislyktes", other: "{n} mislyktes" },
    decimal: ',',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: false,
    output_folder: "Kunne ikke opprette målmappen: {error}",
    settings_not_saved: "Innstillingene kunne ikke lagres: {error}",
    max_width: "Maks. bredde må være mellom 16 og 8192 px",
    no_images: "Ingen bilder å komprimere",
    batch_running: "En komprimering pågår allerede",
    unknown_image: "Ukjent bilde",
    update_offline: "Fikk ikke kontakt med GitHub for å se etter oppdateringer – sjekk internettilkoblingen.",
    update_check_failed: "Kunne ikke se etter oppdateringer: {error}",
    update_busy: "La bildene bli ferdige eller stopp komprimeringen før du oppdaterer",
    no_update: "Ingen oppdatering tilgjengelig",
    update_install_failed: "Oppdateringen kunne ikke installeres: {error}",
    codec_crashed: "Kunne ikke behandle bildet (kodeken krasjet)",
    save_failed: "Kunne ikke lagre i målmappen: {error}",
    file_not_found: "Fant ikke filen",
    file_missing: "Fant ikke filen – er den flyttet eller slettet?",
    not_a_file: "Ikke en fil",
    file_empty: "Filen er tom",
    file_too_large: "Filen er større enn grensen på {limit} MB",
    not_an_image: "Ikke et JPG-, PNG- eller WEBP-bilde",
    no_dimensions: "Kunne ikke lese bildets mål",
    too_many_pixels: "Bildet er for stort ({megapixels} megapiksler; maks. {max})",
    cant_transform: "{kind} kan ikke skaleres eller konverteres uten kvalitetstap, så dette bildet ble hoppet over",
    animated_png: "Animerte PNG-filer",
    animated_webp: "Animerte WebP-filer",
    cmyk_jpeg: "CMYK-JPEG-filer",
    undecodable: "Kunne ikke dekode bildet",
};

static PT_BR: Texts = Texts {
    menu_file: "Arquivo",
    menu_edit: "Editar",
    menu_window: "Janela",
    menu_help: "Ajuda",
    about: "Sobre o SW3 Images",
    check_updates: "Verificar atualizações…",
    settings: "Configurações…",
    add_images: "Adicionar imagens…",
    open_folder: "Abrir a pasta de destino",
    website: "Site da Sustainable WWW",
    on_github: "SW3 Images no GitHub",
    licenses: "Licenças de código aberto",
    services: "Serviços",
    hide: "Ocultar SW3 Images",
    hide_others: "Ocultar outros",
    show_all: "Mostrar tudo",
    quit: if WINDOWS { "Sair" } else { "Encerrar SW3 Images" },
    undo: "Desfazer",
    redo: "Refazer",
    cut: "Recortar",
    copy: "Copiar",
    paste: "Colar",
    select_all: "Selecionar tudo",
    minimize: "Minimizar",
    zoom: "Zoom",
    fullscreen: "Tela cheia",
    close_window: if WINDOWS { "Fechar" } else { "Fechar janela" },
    pick_images: "Adicionar imagens",
    images_filter: "Imagens",
    pick_folder: "Salvar imagens comprimidas em",
    compressed: Plural { one: "{n} imagem comprimida", other: "{n} imagens comprimidas" },
    smaller: "{before} → {after} · {pct}% menor",
    failed: Plural { one: "{n} falhou", other: "{n} falharam" },
    decimal: ',',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: true,
    output_folder: "Não foi possível criar a pasta de destino: {error}",
    settings_not_saved: "Não foi possível salvar suas configurações: {error}",
    max_width: "A largura máxima deve estar entre 16 e 8192 px",
    no_images: "Nenhuma imagem para comprimir",
    batch_running: "Já há uma compressão em andamento",
    unknown_image: "Imagem desconhecida",
    update_offline: "Não foi possível acessar o GitHub para verificar atualizações. Verifique sua conexão com a internet.",
    update_check_failed: "Não foi possível verificar atualizações: {error}",
    update_busy: "Aguarde as imagens terminarem ou pare a compressão antes de atualizar",
    no_update: "Nenhuma atualização disponível",
    update_install_failed: "Não foi possível instalar a atualização: {error}",
    codec_crashed: "Não foi possível processar a imagem (o codec travou)",
    save_failed: "Não foi possível salvar na pasta de destino: {error}",
    file_not_found: "Arquivo não encontrado",
    file_missing: "Arquivo não encontrado. Ele foi movido ou excluído?",
    not_a_file: "Não é um arquivo",
    file_empty: "O arquivo está vazio",
    file_too_large: "O arquivo passa do limite de {limit} MB",
    not_an_image: "Não é uma imagem JPG, PNG ou WEBP",
    no_dimensions: "Não foi possível ler as dimensões da imagem",
    too_many_pixels: "A imagem é grande demais ({megapixels} megapixels; o máximo é {max})",
    cant_transform: "{kind} não podem ser redimensionados nem convertidos sem perder qualidade, então esta imagem foi ignorada",
    animated_png: "PNGs animados",
    animated_webp: "WebPs animados",
    cmyk_jpeg: "JPEGs CMYK",
    undecodable: "Não foi possível decodificar a imagem",
};

static SV: Texts = Texts {
    menu_file: "Arkiv",
    menu_edit: "Redigera",
    menu_window: "Fönster",
    menu_help: "Hjälp",
    about: "Om SW3 Images",
    check_updates: "Sök efter uppdateringar…",
    settings: "Inställningar…",
    add_images: "Lägg till bilder…",
    open_folder: "Öppna målmappen",
    website: "Sustainable WWW:s webbplats",
    on_github: "SW3 Images på GitHub",
    licenses: "Licenser för öppen källkod",
    services: "Tjänster",
    hide: "Göm SW3 Images",
    hide_others: "Göm övriga",
    show_all: "Visa alla",
    quit: if WINDOWS { "Avsluta" } else { "Avsluta SW3 Images" },
    undo: "Ångra",
    redo: "Gör om",
    cut: "Klipp ut",
    copy: "Kopiera",
    paste: "Klistra in",
    select_all: "Markera alla",
    minimize: "Minimera",
    zoom: "Zooma",
    fullscreen: "Helskärm",
    close_window: if WINDOWS { "Stäng" } else { "Stäng fönster" },
    pick_images: "Lägg till bilder",
    images_filter: "Bilder",
    pick_folder: "Spara komprimerade bilder i",
    compressed: Plural { one: "{n} bild komprimerad", other: "{n} bilder komprimerade" },
    smaller: "{before} → {after} · {pct}\u{a0}% mindre",
    failed: Plural { one: "{n} misslyckades", other: "{n} misslyckades" },
    decimal: ',',
    kb: "KB",
    mb: "MB",
    gb: "GB",
    zero_is_singular: false,
    output_folder: "Det gick inte att skapa målmappen: {error}",
    settings_not_saved: "Det gick inte att spara dina inställningar: {error}",
    max_width: "Maxbredden måste vara mellan 16 och 8192 px",
    no_images: "Inga bilder att komprimera",
    batch_running: "En komprimering pågår redan",
    unknown_image: "Okänd bild",
    update_offline: "Det gick inte att nå GitHub för att söka efter uppdateringar – kontrollera din internetanslutning.",
    update_check_failed: "Det gick inte att söka efter uppdateringar: {error}",
    update_busy: "Låt bilderna bli klara eller stoppa komprimeringen innan du uppdaterar",
    no_update: "Det finns ingen uppdatering",
    update_install_failed: "Det gick inte att installera uppdateringen: {error}",
    codec_crashed: "Det gick inte att bearbeta bilden (kodeken kraschade)",
    save_failed: "Det gick inte att spara i målmappen: {error}",
    file_not_found: "Filen hittades inte",
    file_missing: "Filen hittades inte – har den flyttats eller raderats?",
    not_a_file: "Inte en fil",
    file_empty: "Filen är tom",
    file_too_large: "Filen är större än gränsen på {limit} MB",
    not_an_image: "Inte en JPG-, PNG- eller WEBP-bild",
    no_dimensions: "Det gick inte att läsa bildens mått",
    too_many_pixels: "Bilden är för stor ({megapixels} megapixlar; max {max})",
    cant_transform: "{kind} kan inte skalas om eller konverteras utan kvalitetsförlust, så den här bilden hoppades över",
    animated_png: "Animerade PNG-filer",
    animated_webp: "Animerade WebP-filer",
    cmyk_jpeg: "CMYK-JPEG-filer",
    undecodable: "Det gick inte att avkoda bilden",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_unknown_codes_are_rejected() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        for bad in ["", "EN", "en-US", "pt", "xx", "../en", "de\0"] {
            assert_eq!(Lang::from_code(bad), None, "{bad:?}");
        }
        assert_eq!(Lang::default(), Lang::En);
    }

    #[test]
    fn english_is_used_until_a_language_is_chosen() {
        // Tests run in parallel, so none of them changes the app-wide language.
        assert_eq!(current(), Lang::En);
        assert_eq!(texts().settings, "Settings…");
    }

    #[test]
    fn placeholders_survive_translation() {
        // Every template keeps exactly the placeholders the code fills in.
        fn names(s: &str) -> Vec<&str> {
            let mut v: Vec<&str> = s.split('{').skip(1).filter_map(|p| p.split_once('}').map(|(n, _)| n)).collect();
            v.sort_unstable();
            v
        }
        for lang in Lang::ALL {
            let t = lang.texts();
            let check = |what: &str, s: &str, want: &[&str]| assert_eq!(names(s), want, "{} {what}: {s}", lang.code());
            check("compressed.one", t.compressed.one, &["n"]);
            check("compressed.other", t.compressed.other, &["n"]);
            check("failed.one", t.failed.one, &["n"]);
            check("failed.other", t.failed.other, &["n"]);
            check("smaller", t.smaller, &["after", "before", "pct"]);
            check("file_too_large", t.file_too_large, &["limit"]);
            check("too_many_pixels", t.too_many_pixels, &["max", "megapixels"]);
            check("cant_transform", t.cant_transform, &["kind"]);
            for (what, s) in [
                ("output_folder", t.output_folder),
                ("settings_not_saved", t.settings_not_saved),
                ("update_check_failed", t.update_check_failed),
                ("update_install_failed", t.update_install_failed),
                ("save_failed", t.save_failed),
            ] {
                check(what, s, &["error"]);
            }
        }
    }

    #[test]
    fn numbers_and_plurals_follow_the_language() {
        assert_eq!(Lang::En.texts().bytes(3_400_000), "3.4 MB");
        assert_eq!(Lang::De.texts().bytes(3_400_000), "3,4 MB");
        assert_eq!(Lang::Fr.texts().bytes(342_000_000), "342 Mo");
        assert_eq!(Lang::Sv.texts().bytes(2_500_000_000), "2,5 GB");
        assert_eq!(Lang::Da.texts().bytes(400), "1 KB");

        let en = Lang::En.texts();
        assert_eq!(en.plural(&en.compressed, 0), "0 images compressed");
        assert_eq!(en.plural(&en.compressed, 1), "1 image compressed");
        let fr = Lang::Fr.texts();
        assert_eq!(fr.plural(&fr.compressed, 0), "0 image compressée");
        assert_eq!(fr.plural(&fr.compressed, 2), "2 images compressées");
        let es = Lang::Es.texts();
        assert_eq!(es.plural(&es.failed, 3), "3 fallaron");
    }

    #[test]
    fn problems_are_translated() {
        let de = Lang::De.texts();
        assert_eq!(de.problem(Problem::NotAnImage), "Kein JPG-, PNG- oder WEBP-Bild");
        assert_eq!(
            de.problem(Problem::TooManyPixels { megapixels: 96, max: 90 }),
            "Das Bild ist zu groß (96 Megapixel; maximal 90)"
        );
        assert!(Lang::Fr.texts().problem(Problem::CantTransform(Protected::CmykJpeg)).starts_with("Les JPEG CMJN ne peuvent"));
        // English matches the engine's own wording.
        for p in [Problem::FileMissing, Problem::NotAnImage, Problem::CantTransform(Protected::AnimatedWebp)] {
            let engine = p.to_string();
            let expected = engine[..1].to_uppercase() + &engine[1..];
            assert_eq!(Lang::En.texts().problem(p), expected);
        }
    }
}
