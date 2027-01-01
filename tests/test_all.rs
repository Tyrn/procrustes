use const_format::formatcp;
use procrustes::helpers::{
    has_ext_of, human_fine, is_audiofile_ext, str_shrink, str_strip_numbers,
};
use procrustes::{icons::LINK_ICON, initials::initials};
use std::path::{Path, PathBuf};
use unicode_segmentation::UnicodeSegmentation;

#[test]
fn test_format() {
    assert_eq!(format!("{:01$}", 1, 4), "0001");
    assert_eq!(format!("{:+}", 4), "+4");
    assert_eq!(format!("{:+}", -4), "-4");
}

#[test]
fn test_std_path() {
    let sep = std::path::MAIN_SEPARATOR;
    let a1 = PathBuf::from(format!("{}{}{}", "alfa", sep, "bravo"));
    let a11 = PathBuf::from("alfa".to_owned() + &sep.to_string() + "bravo");
    let a2: PathBuf = [PathBuf::from("alfa"), PathBuf::from("bravo")]
        .into_iter()
        .collect();
    let mut a3 = PathBuf::from("alfa");
    a3.push("bravo");

    assert_eq!(a1, a11);
    assert_eq!(a1, a2);
    assert_eq!(a1, a3);
}

#[test]
fn test_string() {
    let simp = "The Good Soldier SvejkThe Good Soldier Svejk";
    let diac = "Osudy dobrého vojáka Švejka za světové války";

    assert_eq!(simp.len(), 44);
    assert_eq!(diac.len(), 50);
    assert_eq!(diac.chars().count(), 44);
    assert_eq!(diac.graphemes(true).count(), 44);

    let (head, _) = diac.split_at(10);
    assert_eq!(head, "Osudy dobr");

    assert!(!diac.is_char_boundary(11));

    // let (head, _) = diac.split_at(11);
    // assert_eq!(head, "Osudy dobre");

    // There is a way to violate a string:
    let (head, _) = diac.as_bytes().split_at(11);
    assert_eq!(String::from_utf8_lossy(head), "Osudy dobr�");

    let (head, _) = diac.split_at(12);
    assert_eq!(head, "Osudy dobré");

    // Magnificent and irresistible!
    assert_eq!(diac.get(..12).unwrap(), "Osudy dobré");
    assert_eq!(diac.get(33..).unwrap(), " světové války");

    // Now on Vec<char>:
    let vecd = diac.chars().collect::<Vec<char>>();

    let (head, _) = vecd.split_at(10);
    assert_eq!(head.iter().collect::<String>(), "Osudy dobr");

    let (head, _) = vecd.split_at(11);
    assert_eq!(head.iter().collect::<String>(), "Osudy dobré");
}

#[test]
fn test_str_shrink() {
    let lat1 = "The quick brown fox jumps over the lazy dog!";
    let cyr1 = "Однажды играли в карты у конногвардейца На..";

    assert_eq!(lat1.len(), 44);
    assert_eq!(cyr1.len(), 80);

    assert_eq!(cyr1.chars().collect::<Vec<char>>().len(), 44);

    assert_eq!(str_shrink(cyr1, 10), formatcp!("Однаж {LINK_ICON} На.."));
    assert_eq!(
        str_shrink(lat1, 20),
        formatcp!("The quick {LINK_ICON} lazy dog!")
    );
    assert_eq!(
        str_shrink(cyr1, 20),
        formatcp!("Однажды иг {LINK_ICON} дейца На..")
    );
    assert_eq!(
        str_shrink(lat1, 30),
        formatcp!("The quick brown {LINK_ICON} r the lazy dog!")
    );
    assert_eq!(
        str_shrink(cyr1, 30),
        formatcp!("Однажды играли {LINK_ICON} огвардейца На..")
    );
    assert_eq!(
        str_shrink(lat1, 43),
        formatcp!("The quick brown fox j {LINK_ICON} ps over the lazy dog!")
    );
    assert_eq!(
        str_shrink(cyr1, 43),
        formatcp!("Однажды играли в карт {LINK_ICON} у конногвардейца На..")
    );
    assert_eq!(str_shrink(lat1, 44), lat1);
    assert_eq!(str_shrink(cyr1, 44), cyr1);
}

#[test]
fn test_is_audiofile_ext() {
    assert!(is_audiofile_ext(Path::new("charlie.ogg")));
    assert!(is_audiofile_ext(Path::new("charlie.MP3")));
    assert!(!is_audiofile_ext(Path::new("charlie.pdf")));
    assert!(!is_audiofile_ext(Path::new("charlie")));
}

#[test]
fn test_has_ext_of() {
    assert!(has_ext_of("charlie.ogg", "OGG"));
    assert!(has_ext_of("charlie.ogg", ".ogg"));
    assert!(!has_ext_of("charlie.ogg", "mp3"));
}

#[test]
fn test_str_strip_numbers() {
    assert_eq!(str_strip_numbers("ab11cdd02k.144"), vec![11, 2, 144]);
    assert_eq!(str_strip_numbers("_007:40_"), vec![7, 40]);
    assert!(str_strip_numbers("Ignacio Vazquez-Abrams").is_empty());
}

#[test]
fn test_human_fine() {
    assert_eq!(human_fine(0), "0");
    assert_eq!(human_fine(1), "1");
    assert_eq!(human_fine(42), "42");
    assert_eq!(human_fine(1800), "2kB");
    assert_eq!(human_fine(123456789), "117.7MB");
    assert_eq!(human_fine(123456789123), "114.98GB");
    assert_eq!(human_fine(1024), "1kB");
    assert_eq!(human_fine(1024.0_f64.powi(2) as u64), "1.0MB");
    assert_eq!(human_fine(1024.0_f64.powi(3) as u64), "1.00GB");
    assert_eq!(human_fine(1024.0_f64.powi(4) as u64), "1.00TB");
}

#[test]
fn test_initials_plain() {
    let plain = |authors: &str| initials(false, authors);

    assert_eq!(plain(""), "");
    assert_eq!(plain(" "), "");
    assert_eq!(plain(".. , .. "), "");
    assert_eq!(plain(" ,, .,"), "");
    assert_eq!(plain("- , -I.V.-A,E.C.N-, ."), "I.V-A.,E.C.N.");
    assert_eq!(plain("Apsley Cherry-Garrard"), "A.C-G.");
    assert_eq!(plain("Windsor Saxe-\tCoburg - Gotha"), "W.S-C-G.");
    assert_eq!(plain("Elisabeth Kubler-- - Ross"), "E.K-R.");
    assert_eq!(plain("  Fitz-Simmons Ashton-Burke Leigh"), "F-S.A-B.L.");
    assert_eq!(plain("Arleigh \"31-knot\"Burke "), "A.B.");
    assert_eq!(plain("Hans-Adam von und zu Liechtenstein"), "H-A.v.u.z.L.");
    assert_eq!(plain("Anselm haut Rodric"), "A.h.R.");
    assert_eq!(plain("Ансельм от Родрик"), "А.о.Р.");
    assert_eq!(plain("Leonardo Wilhelm DiCaprio"), "L.W.DiC.");
    assert_eq!(plain("De Beers, Guido van Rossum"), "D.B.,G.v.R.");
    assert_eq!(plain("Манфред фон Рихтгофен"), "М.ф.Р.");
    assert_eq!(plain("Armand Jean du Plessis"), "A.J.d.P.");
    assert_eq!(plain("A. Strugatsky, B...Strugatsky."), "A.S.,B.S.");
    assert_eq!(plain("Rory O'Connor"), "R.O'C.");
    assert_eq!(plain("Öwyn Do'Üwr"), "Ö.Do'Ü.");
    assert_eq!(plain("'"), "'.");
    assert_eq!(plain("Jason dinAlt"), "J.dinA.");
    assert_eq!(plain("Jackie McGee"), "J.McG.");
    assert_eq!(plain("Ross Macdonald"), "R.M.");
    assert_eq!(plain("DAMadar"), "DA.");
    assert_eq!(plain("Karl Hård af Segerstad"), "K.H.a.S.");
    assert_eq!(plain("Плиний Старший"), "П.Ст.");
    assert_eq!(plain("Pliny the Elder"), "P.t.E.");
    assert_eq!(plain("Плиний Младший"), "П.Мл.");
    assert_eq!(plain("Плиний Мл."), "П.Мл.");
    assert_eq!(plain("George Smith Patton Jr."), "G.S.P.Jr.");
    assert_eq!(plain("Redington Sr"), "R.Sr.");
    assert_eq!(plain("José Ortega y Gasset"), "J.O.y.G.");
    assert_eq!(plain("Хосе Ортега-и-Гассет"), "Х.О-и-Г.");
    assert_eq!(plain("Santiago Ramón y Cajal"), "S.R.y.C.");
    assert_eq!(plain("Сантьяго Рамон-и-Кахаль"), "С.Р-и-К.");
    assert_eq!(
        plain("Harry \"Bing\" Crosby, Kris \"Tanto\" Paronto"),
        "H.C.,K.P."
    );
    assert_eq!(
        plain("William J. \"Wild Bill\" Donovan, Marta \"Cinta Gonzalez"),
        "W.J.D.,M.C.G."
    );
    assert_eq!(
        plain("Charles de Batz de Castelmore d'Artagnan"),
        "C.d.B.d.C.d'A."
    );
}

#[test]
fn test_initials_smart() {
    let smart = |authors: &str| initials(true, authors);

    assert_eq!(smart("John ronald reuel Tolkien"), "J.R.R.T.");
    assert_eq!(smart("  e.B.Sledge "), "E.B.S.");
    assert_eq!(smart(", a. g, "), "A.G.");
    assert_eq!(smart("Bartolomé de las casas"), "B.d.l.C.");
    assert_eq!(smart("melroy van den berg"), "M.v.d.B.");
    assert_eq!(smart("мелрой ван ден берг"), "М.в.д.Б.");
    assert_eq!(smart("леонардо вильгельм ди каприо"), "Л.В.д.К.");
    assert_eq!(smart("kapitän zur see"), "K.z.S.");
    assert_eq!(smart("a.s.,b.s."), "A.S.,B.S.");
    assert_eq!(smart("Иржи Кропачек,, йозеф Новотный"), "И.К.,Й.Н.");
    assert_eq!(smart("öwyn Do'üwr"), "Ö.D.");
    assert_eq!(smart("johannes diderik van der waals"), "J.D.v.d.W.");
    assert_eq!(smart("Джордж Смит паттон ст"), "Д.С.П.ст.");
    assert_eq!(smart("язон динАльт, шарль д'Артаньян"), "Я.динА.,Ш.д'А.");
    assert_eq!(smart("шарль д'артаньян"), "Ш.Д.");
    assert_eq!(
        smart("mario Del monaco, Hutchinson of London"),
        "M.D.M.,H.o.L."
    );
}
