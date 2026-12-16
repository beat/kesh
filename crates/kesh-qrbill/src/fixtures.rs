//! Story 85-6 (AC-1) — **le constructeur de test unique** de [`InvoicePdfData`], pour les
//! tests de la crate, ses tests d'intégration, son exemple de capture et les tests de
//! `kesh-api` (dev-dépendance avec `test-support`). Réservé aux tests : absent de toute
//! construction de production.
//!
//! Une pièce de test se construit par [`piece_de_test`] et s'ajuste par la mise à jour de
//! structure (`InvoicePdfData { invoice_number: …, ..piece_de_test(lignes) }`) : un champ
//! neuf d'une story voisine (88-3b : `affichage_des_prix`) s'ajoute **ici seulement**.

use chrono::NaiveDate;
use kesh_core::accounting::VatRounding;
use kesh_core::accounting::pied::{ArrondiPied, LignePied, pied};
use rust_decimal::Decimal;

use crate::types::{Currency, InvoiceLinePdf, InvoicePdfData, LinePdfKind, Pied};

/// Le pied **par ligne** (règle des pièces d'avant l'Epic 85) des lignes chiffrées, arrondi
/// aux 5 centimes figé à `arrondi` — les sommes que `kesh-api` faisait avant la Story 85-3.
/// Une ligne de test porte un code `code_id` si on le lui donne par [`pied_code`].
pub fn pied_par_ligne(lignes: &[InvoiceLinePdf], arrondi: Decimal) -> Pied {
    pied_des(lignes, arrondi, None)
}

/// [`pied_par_ligne`], **chaque** ligne chiffrée portant le code `code_id` : une pièce codée.
pub fn pied_code(lignes: &[InvoiceLinePdf], arrondi: Decimal, code_id: i64) -> Pied {
    pied_des(lignes, arrondi, Some(code_id))
}

fn pied_des(lignes: &[InvoiceLinePdf], arrondi: Decimal, code_id: Option<i64>) -> Pied {
    let lignes: Vec<LignePied> = lignes
        .iter()
        .filter(|l| l.kind == LinePdfKind::Priced)
        .map(|l| LignePied {
            code_id,
            ..LignePied::net(l.line_total, l.vat_rate)
        })
        .collect();
    pied(&lignes, VatRounding::PerLine, ArrondiPied::Fige(arrondi))
        .expect("pied d'une pièce de test hors taxe")
}

/// Les libellés, dans la langue d'un rendu, des lignes dont l'oracle d'AC-3 (Story 85-6)
/// compare le montant (colonne des totaux, x = 180 mm).
pub struct LibellesDesMontants<'a> {
    /// Le mot du libellé d'une ligne de TVA (`VAT`, `TVA`…), suivi d'un taux.
    pub tva: &'a str,
    /// Les libellés du total : « TTC » d'avant et d'après, et le « Total » sans taxe d'un pied
    /// sans taux positif (revue P2 de la 85-6).
    pub total: &'a [&'a str],
    /// Les libellés exacts dont le montant se compare tel quel (arrondi, rappel…).
    pub exacts: &'a [&'a str],
    /// Les libellés de la première ligne du pied : le sous-total d'avant, le net d'après.
    pub sous_total: &'a [&'a str],
}

/// Les libellés anglais (`QrBillI18n::default()`) de l'oracle d'AC-3.
pub const LIBELLES_ANGLAIS: LibellesDesMontants<'static> = LibellesDesMontants {
    tva: "VAT",
    total: &["Total (incl. VAT)", "Total"],
    exacts: &["Rounding", "Already paid", "Amount due", "Reminder fees"],
    sous_total: &["Subtotal", "Net"],
};

/// Les libellés français de l'oracle d'AC-3.
pub const LIBELLES_FRANCAIS: LibellesDesMontants<'static> = LibellesDesMontants {
    tva: "TVA",
    total: &["Total TTC", "Total"],
    exacts: &["Arrondi", "Déjà réglé", "Reste à payer", "Frais de rappel"],
    sous_total: &["Sous-total", "Net"],
};

/// `true` pour un taux écrit (`8.10%`, `0.00%`, `8,1 %`, `0%`…) : un nombre suivi de « % ».
pub fn est_un_taux(t: &str) -> bool {
    let Some(nombre) = t.strip_suffix('%') else {
        return false;
    };
    let nombre = nombre.trim_end();
    !nombre.is_empty()
        && nombre
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
}

/// Les textes d'un rendu, chaque taux remplacé par un même jeton (Story 85-6, AC-16).
pub fn taux_normalises(textes: Vec<(f32, f32, String)>) -> Vec<(f32, f32, String)> {
    textes
        .into_iter()
        .map(|(x, y, t)| {
            if est_un_taux(&t) {
                (x, y, "<taux>".into())
            } else {
                (x, y, t)
            }
        })
        .collect()
}

/// **L'oracle d'AC-3 (Story 85-6)** — les montants d'un rendu qui ne doivent pas changer,
/// par groupe : la TVA par taux (montants seuls, triés : l'ordre et l'écriture des taux
/// changent), chaque libellé exact, le sous-total (net), et toute la section de paiement
/// (y < 105 mm : le montant de la QR ; `qr` faux pour un avoir, qui n'en a pas). Deux rendus
/// d'une même pièce, avant et après, doivent rendre la même liste.
pub fn montants_comparables(
    textes: &[(f32, f32, String)],
    l: &LibellesDesMontants<'_>,
    qr: bool,
) -> Vec<(String, Vec<String>)> {
    let montants = |libelle: &dyn Fn(&str) -> bool| -> Vec<String> {
        textes
            .iter()
            .filter(|(x, _, t)| *x < 179.0 && libelle(t))
            .map(|(_, y, _)| {
                textes
                    .iter()
                    .find(|(x, ty, _)| (x - 180.0).abs() < 0.01 && (ty - y).abs() < 0.01)
                    .map(|(_, _, t)| t.clone())
                    .unwrap_or_else(|| panic!("aucun montant à y = {y}"))
            })
            .collect()
    };
    let prefixe = format!("{} ", l.tva);
    let mut tva = montants(&|t: &str| t.starts_with(&prefixe) && t.contains('%'));
    tva.sort();
    let mut groupes = vec![
        ("TVA par taux".to_string(), tva),
        (
            "total".to_string(),
            montants(&|t: &str| l.total.contains(&t)),
        ),
    ];
    for libelle in l.exacts {
        groupes.push((libelle.to_string(), montants(&|t: &str| t == *libelle)));
    }
    groupes.push((
        "sous-total".to_string(),
        montants(&|t: &str| l.sous_total.contains(&t)),
    ));
    if qr {
        groupes.push((
            "section de paiement".to_string(),
            textes
                .iter()
                .filter(|(_, y, _)| *y < 105.0)
                .map(|(x, y, t)| format!("{x} {y} {t}"))
                .collect(),
        ));
    }
    groupes
}

/// Une pièce de test : ces lignes, leur pied par ligne sans arrondi, aucune mention, aucun
/// numéro TVA, aucun pays, en-tête et destinataire vides, CHF, ni rappel ni référence.
pub fn piece_de_test(lignes: Vec<InvoiceLinePdf>) -> InvoicePdfData {
    let pied = pied_par_ligne(&lignes, Decimal::ZERO);
    InvoicePdfData {
        invoice_number: String::new(),
        invoice_date: NaiveDate::from_ymd_opt(2026, 4, 14).expect("date"),
        due_date: None,
        payment_terms: None,
        creditor_name: String::new(),
        creditor_address_lines: Vec::new(),
        creditor_ide: None,
        creditor_phone: None,
        creditor_email: None,
        creditor_website: None,
        debtor_name: String::new(),
        debtor_address_lines: Vec::new(),
        debtor_client_number: None,
        lines: lignes,
        pied,
        mentions: Vec::new(),
        creditor_vat_number: None,
        debtor_vat_number: None,
        supply_country: None,
        currency: Currency::Chf,
        origin_reference: None,
        reminder: None,
    }
}
