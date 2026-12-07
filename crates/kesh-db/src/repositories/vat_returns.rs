//! Repository `vat_returns` — les décomptes de TVA déposés, leurs lignes
//! comptées et leurs pièces (Story 84-1, Epic 84 « TVA-4 »).
//!
//! **Multi-tenant** : toutes les fonctions exigent `company_id`. Une ligne d'une
//! autre société est **indiscernable** d'une ligne absente (`NotFound` / `None` ;
//! la route rend `404 VAT_RETURN_NOT_FOUND`, C-0-10).
//!
//! **Refus de règle** : [`DbError::VatReturnRefused`] portant un
//! [`RefusDecompte`] typé (C-1-17) ; une version périmée rend
//! [`DbError::OptimisticLockConflict`].
//!
//! **Horloge** : aucun horodatage d'une transition ne vient du serveur SQL ;
//! `created_at`, `filed_at` et `reopened_at` sont passés par l'appelant
//! (horloge injectable de l'API). `updated_at` reste celui du serveur
//! (technique).
//!
//! # Ordre unique des verrous (C-0-8, précisé par C-0-13)
//!
//! Pris **par le dépôt lui-même** (prendre deux fois la sentinelle dans une
//! transaction est sans effet) :
//!
//! 1. ligne `companies` de la société, `FOR UPDATE` (sentinelle,
//!    `bank_accounts::acquire_company_sentinel_lock`) ;
//! 2. ligne `vat_years (company_id, year)`, `FOR UPDATE` ;
//! 3. **dépôt seulement** : les exercices qui chevauchent
//!    `[period_start, period_end]`, `FOR UPDATE`, par `start_date` croissant —
//!    **avant** `vat_returns` : un écrivain du journal tient l'exercice puis lit
//!    `vat_returns` en partagé ;
//! 4. **toutes** les versions `vat_returns (company_id, year, period)`,
//!    `FOR UPDATE` — pour le dépôt d'une concordance `annual`, toutes les
//!    versions de l'année (C-0-16) ;
//! 5. **dépôt seulement** : les écritures comptées (`journal_entries`,
//!    `FOR UPDATE`, par `id` croissant, par paquets bornés).
//!
//! Un geste saute les rangs qui ne le concernent pas, il ne les inverse jamais.
//! **Aucune lecture consistante (sans verrou) avant la fin des verrous** : sous
//! REPEATABLE READ, la vue de la transaction naît à la première lecture sans
//! verrou. Les fonctions qui reçoivent un `id` localisent la période par une
//! lecture **verrouillante** (`LOCK IN SHARE MODE`) de la ligne, juste après la
//! sentinelle ; les lignes du brouillon qui désignent les écritures à verrouiller
//! se lisent aussi en `LOCK IN SHARE MODE`. Les cycles restants avec les
//! écrivains du journal sont détectés par InnoDB (1213) : toute route qui appelle
//! une fonction de statut s'enveloppe de `retry_on_deadlock`.
//!
//! # Inventaire clos des écritures d'une ligne non brouillon (C-1-18)
//!
//! « Un décompte déposé ne se réécrit jamais » : aucune fonction ne modifie, sur
//! une ligne `filed`, `reopened` ou `superseded`, ni l'instantané (`figures`,
//! `rounding_5ct`, `method`, `periodicity`, `consideration`, lignes), ni la
//! période (`year`, `period`, bornes), ni le dépôt (`kind`, `revision`,
//! `supersedes_id`, `filed_at`, `filed_by`, `xml_sha256`, `created_*`), ni la
//! réouverture une fois posée, **tant que la version n'est pas rouverte de
//! nouveau** (seule [`mark_reopened_in_tx`] la remplace, sur une version `filed`
//! regelée par une concordance ; l'instant et le motif remplacés sont consignés à
//! l'audit `vat_return.reopened` par 84-4a : la ligne ne les garde plus).
//! **Seules** écritures admises après le dépôt :
//!
//! - les trois transitions `filed → reopened` ([`mark_reopened_in_tx`]),
//!   `reopened → superseded` ([`mark_filed_in_tx`] du rectificatif) et
//!   `reopened → filed` au dépôt d'une concordance annuelle
//!   ([`mark_reopened_refiled_in_tx`], C-0-16) — colonnes de statut, de
//!   réouverture (posées par la première, laissées telles par la troisième) et
//!   `version` ;
//! - les colonnes `rf_reference`, `amount_due` et `settlement_entry_id`, écrites
//!   par la story « Comptabiliser et payer », hors de l'Epic 84 (C-0-3, C-0-11) ;
//!   aucune fonction de ce module n'y touche.
//!
//! Toute fonction neuve qui écrit `vat_returns` s'inscrit à cet inventaire.
//! Aucune ligne de `vat_return_lines` d'un non-brouillon ne s'écrit ni ne se
//! supprime ; `vat_return_documents` ne se supprime jamais.
//!
//! # Lectures du gel
//!
//! Écrites par la Story 84-2 dans ce module (C-1-19), sur les index
//! `idx_vat_returns_company_status_period` et `idx_vat_return_lines_*` de la
//! migration ; le statut se lie par [`VatReturnStatus::as_str`], jamais par un
//! littéral. Seul `filed` gèle.

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_returns::{
    DemandeCreation, InstantaneDecompte, LigneInstantanee, RefusDecompte, VatReturnKind,
    VatReturnStatus, VersionExistante, VersionRemplacee, controler_creation, controler_reouverture,
};
use sqlx::{Acquire, MySql, QueryBuilder, Transaction};

use crate::entities::vat_return::{VatReturnDocumentRecord, VatReturnLineRecord, VatReturnRecord};
use crate::errors::{DbError, map_db_error};
use crate::repositories::bank_accounts::acquire_company_sentinel_lock;

/// Les colonnes lues d'un décompte (`current_slot` n'est pas lue).
const COLONNES: &str = "id, company_id, year, period, period_start, period_end, kind, revision, \
     status, method, periodicity, consideration, CAST(figures AS CHAR) AS figures_json, \
     rounding_5ct, xml_sha256, rf_reference, amount_due, filed_at, filed_by, supersedes_id, \
     settlement_entry_id, reopened_at, reopened_by, reopen_reason, version, created_at, \
     created_by, updated_at";

/// Les colonnes lues d'une ligne comptée.
const COLONNES_LIGNES: &str = "id, vat_return_id, company_id, journal_entry_id, \
     journal_entry_line_id, entry_number, entry_date, account_id, account_number, vat_code_id, \
     vat_code, rate_category, vat_role, line_amount, form_box, rate, amount, base_amount";

/// Les colonnes lues d'une pièce.
const COLONNES_PIECES: &str = "id, vat_return_id, company_id, kind, storage_path, \
     original_filename, mime_type, size_bytes, sha256, uploaded_at, uploaded_by";

/// Taille des paquets d'insertion et de verrouillage.
const PAQUET: usize = 500;

fn refus(r: RefusDecompte) -> DbError {
    DbError::VatReturnRefused(r)
}

/// La période d'un décompte, localisée par une lecture verrouillante.
struct Localisation {
    year: i16,
    period: i16,
    period_start: NaiveDate,
    period_end: NaiveDate,
    kind: String,
}

/// Rang 1 puis localisation de la ligne `id` (`LOCK IN SHARE MODE`, qui ne crée
/// pas de vue) ; `NotFound` pour un `id` absent ou d'une autre société.
async fn sentinelle_et_localisation(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Localisation, DbError> {
    acquire_company_sentinel_lock(tx, company_id).await?;
    let ligne: Option<(i16, i16, NaiveDate, NaiveDate, String)> = sqlx::query_as(
        "SELECT year, period, period_start, period_end, kind FROM vat_returns \
         WHERE id = ? AND company_id = ? LOCK IN SHARE MODE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let (year, period, period_start, period_end, kind) = ligne.ok_or(DbError::NotFound)?;
    Ok(Localisation {
        year,
        period,
        period_start,
        period_end,
        kind,
    })
}

/// Les rangs 2, 3 (si `exercices`) et 4 de l'ordre des verrous ; le rang 1 est
/// déjà pris. Rend les versions verrouillées : celles de la période, ou de
/// l'année entière si `period` vaut `None`. **Seul** endroit où ces rangs se
/// posent (DRY).
async fn verrouiller_rangs_2_a_4(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    year: i16,
    period: Option<i16>,
    exercices: Option<(NaiveDate, NaiveDate)>,
) -> Result<Vec<VatReturnRecord>, DbError> {
    // Rang 2 — l'année de TVA (aucune ligne : verrou d'intervalle, sans effet).
    let _: Vec<(i64,)> =
        sqlx::query_as("SELECT id FROM vat_years WHERE company_id = ? AND year = ? FOR UPDATE")
            .bind(company_id)
            .bind(year)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
    // Rang 3 — les exercices qui chevauchent la période (dépôt seulement).
    if let Some((du, au)) = exercices {
        let _: Vec<(i64,)> = sqlx::query_as(
            "SELECT id FROM fiscal_years WHERE company_id = ? AND start_date <= ? \
             AND end_date >= ? ORDER BY start_date FOR UPDATE",
        )
        .bind(company_id)
        .bind(au)
        .bind(du)
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?;
    }
    // Rang 4 — les versions de la période (ou de l'année).
    let versions = match period {
        Some(p) => {
            sqlx::query_as::<_, VatReturnRecord>(&format!(
                "SELECT {COLONNES} FROM vat_returns \
                 WHERE company_id = ? AND year = ? AND period = ? FOR UPDATE"
            ))
            .bind(company_id)
            .bind(year)
            .bind(p)
            .fetch_all(&mut **tx)
            .await
        }
        None => {
            sqlx::query_as::<_, VatReturnRecord>(&format!(
                "SELECT {COLONNES} FROM vat_returns \
                 WHERE company_id = ? AND year = ? FOR UPDATE"
            ))
            .bind(company_id)
            .bind(year)
            .fetch_all(&mut **tx)
            .await
        }
    }
    .map_err(map_db_error)?;
    Ok(versions)
}

/// Verrouille un décompte et les versions de sa période (rangs 1, 2 et 4) et
/// rend la ligne `id` verrouillée. Prend **elle-même** la sentinelle : les
/// appelants (84-6a, routes de contrôle de version) ne l'appellent pas
/// séparément. `NotFound` pour un `id` absent ou d'une autre société (la
/// sentinelle prise, rien d'autre).
pub async fn lock_for_update_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<VatReturnRecord, DbError> {
    let loc = sentinelle_et_localisation(tx, company_id, id).await?;
    let versions =
        verrouiller_rangs_2_a_4(tx, company_id, loc.year, Some(loc.period), None).await?;
    versions
        .into_iter()
        .find(|v| v.id == id)
        .ok_or(DbError::NotFound)
}

/// Lit une ligne `id` de la société, `FOR UPDATE`.
async fn relire_pour_maj(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<VatReturnRecord, DbError> {
    sqlx::query_as::<_, VatReturnRecord>(&format!(
        "SELECT {COLONNES} FROM vat_returns WHERE id = ? AND company_id = ? FOR UPDATE"
    ))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)
}

fn version_existante(v: &VatReturnRecord) -> Result<VersionExistante, DbError> {
    Ok(VersionExistante {
        id: v.id,
        status: v.status()?,
        revision: v.revision,
    })
}

fn periode_u32(v: &VatReturnRecord) -> Result<u32, DbError> {
    u32::try_from(v.period)
        .map_err(|_| DbError::Invariant(format!("vat_returns {} : période {}", v.id, v.period)))
}

/// Crée un brouillon et ses lignes comptées (rangs 1, 2 et 4 ; année et
/// période **tirées de l'instantané**). Une version remplacée d'une autre
/// société ou d'une autre période rend `NotFound` (seules les versions
/// verrouillées de la période sont lues). Les règles de création sont celles de
/// [`controler_creation`] ; l'unicité partielle reste une défense
/// (`UniqueConstraintViolation`, inatteignable sous la sentinelle). Période,
/// bornes, réglages et arrondi viennent de l'instantané, jamais d'un second
/// argument ; `created_at` vient de l'appelant.
#[allow(clippy::too_many_arguments)]
pub async fn create_draft_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    user_id: i64,
    created_at: NaiveDateTime,
    kind: VatReturnKind,
    supersedes_id: Option<i64>,
    instantane: &InstantaneDecompte,
    lignes: &[LigneInstantanee],
) -> Result<VatReturnRecord, DbError> {
    let p = &instantane.period;
    p.controler_coherence()
        .map_err(|e| DbError::Invariant(e.to_string()))?;
    let year = i16::try_from(p.year)
        .map_err(|_| DbError::Invariant(format!("année hors de SMALLINT : {}", p.year)))?;
    let period = i16::try_from(p.number)
        .map_err(|_| DbError::Invariant(format!("période hors de SMALLINT : {}", p.number)))?;
    acquire_company_sentinel_lock(tx, company_id).await?;
    let versions = verrouiller_rangs_2_a_4(tx, company_id, year, Some(period), None).await?;
    let remplacee = match supersedes_id {
        None => None,
        Some(sid) => {
            let v = versions
                .iter()
                .find(|v| v.id == sid)
                .ok_or(DbError::NotFound)?;
            Some(VersionRemplacee {
                id: v.id,
                status: v.status()?,
                kind: v.kind()?,
                year: i32::from(v.year),
                period: periode_u32(v)?,
                revision: v.revision,
            })
        }
    };
    let existants = versions
        .iter()
        .map(version_existante)
        .collect::<Result<Vec<_>, _>>()?;
    let revision = controler_creation(
        &DemandeCreation {
            kind,
            year: p.year,
            period: p.number,
            remplacee,
        },
        &existants,
    )
    .map_err(refus)?;
    let resultat = sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, \
         supersedes_id, created_at, created_by) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(year)
    .bind(period)
    .bind(p.calendar_from)
    .bind(p.calendar_till)
    .bind(kind.as_str())
    .bind(revision)
    .bind(VatReturnStatus::Draft.as_str())
    .bind(instantane.method.as_str())
    .bind(p.periodicity.as_str())
    .bind(instantane.consideration.as_str())
    .bind(instantane.vers_json())
    .bind(instantane.round_payable_to_5ct)
    .bind(supersedes_id)
    .bind(created_at)
    .bind(user_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let id = i64::try_from(resultat.last_insert_id())
        .map_err(|_| DbError::Invariant("identifiant de décompte hors de i64".into()))?;
    for paquet in lignes.chunks(PAQUET) {
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
            "INSERT INTO vat_return_lines (vat_return_id, company_id, journal_entry_id, \
             journal_entry_line_id, entry_number, entry_date, account_id, account_number, \
             vat_code_id, vat_code, rate_category, vat_role, line_amount, form_box, rate, \
             amount, base_amount) ",
        );
        qb.push_values(paquet, |mut b, l| {
            b.push_bind(id)
                .push_bind(company_id)
                .push_bind(l.journal_entry_id)
                .push_bind(l.journal_entry_line_id)
                .push_bind(l.entry_number)
                .push_bind(l.entry_date)
                .push_bind(l.account_id)
                .push_bind(l.account_number.clone())
                .push_bind(l.vat_code_id)
                .push_bind(l.vat_code.clone())
                .push_bind(l.rate_category.clone())
                .push_bind(l.vat_role.as_str())
                .push_bind(l.line_amount)
                .push_bind(l.form_box.map(i32::from))
                .push_bind(l.rate)
                .push_bind(l.amount)
                .push_bind(l.base_amount);
        });
        qb.build().execute(&mut **tx).await.map_err(map_db_error)?;
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Supprime un brouillon et ses lignes (`lock_for_update_in_tx` d'abord). Un
/// non-brouillon rend [`RefusDecompte::Immuable`] ; une version périmée,
/// `OptimisticLockConflict`. Les lignes sont supprimées **avant** la ligne (FK
/// `RESTRICT`, C-1-9) ; un brouillon qui porte une pièce est refusé par la FK
/// (`ForeignKeyViolation`).
pub async fn delete_draft_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
) -> Result<(), DbError> {
    let v = lock_for_update_in_tx(tx, company_id, id).await?;
    let status = v.status()?;
    if !status.est_supprimable() {
        return Err(refus(RefusDecompte::Immuable { status }));
    }
    if v.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    sqlx::query("DELETE FROM vat_return_lines WHERE vat_return_id = ? AND company_id = ?")
        .bind(id)
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    let r = sqlx::query("DELETE FROM vat_returns WHERE id = ? AND company_id = ? AND status = ?")
        .bind(id)
        .bind(company_id)
        .bind(VatReturnStatus::Draft.as_str())
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(DbError::Invariant(format!(
            "vat_returns {id} : brouillon verrouillé non supprimé"
        )));
    }
    Ok(())
}

/// Verrouille un brouillon pour son dépôt : rangs 1 à 5 (sentinelle,
/// `vat_years`, **exercices qui chevauchent la période**, versions de la période
/// — de l'année entière pour un `annual`, C-0-16 —, puis écritures comptées).
/// Contrôle le statut `draft` ([`RefusDecompte::DejaDepose`] sur l'id visé sinon)
/// et la version.
///
/// **Toutes ses lectures sont verrouillantes** : l'appelant (84-3a) l'appelle
/// avant toute lecture ordinaire de la transaction, puis recalcule le formulaire
/// sur la même transaction — une création codée concurrente, qui tient
/// l'exercice de sa date, est soit commitée avant (vue par le recalcul), soit
/// après (elle lit alors `filed` et refuse, 84-2).
pub async fn lock_for_filing_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
) -> Result<VatReturnRecord, DbError> {
    let loc = sentinelle_et_localisation(tx, company_id, id).await?;
    let annuel = loc.kind == VatReturnKind::Annual.as_str();
    let versions = verrouiller_rangs_2_a_4(
        tx,
        company_id,
        loc.year,
        (!annuel).then_some(loc.period),
        Some((loc.period_start, loc.period_end)),
    )
    .await?;
    let v = versions
        .into_iter()
        .find(|v| v.id == id)
        .ok_or(DbError::NotFound)?;
    let status = v.status()?;
    if status != VatReturnStatus::Draft {
        return Err(refus(RefusDecompte::DejaDepose {
            existing_id: v.id,
            status,
            revision: v.revision,
        }));
    }
    if v.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    // Rang 5 — les écritures comptées : lignes du brouillon lues en partagé,
    // puis écritures verrouillées par `id` croissant, par paquets.
    let mut ecritures: Vec<i64> = sqlx::query_scalar(
        "SELECT journal_entry_id FROM vat_return_lines \
         WHERE vat_return_id = ? AND company_id = ? ORDER BY journal_entry_id \
         LOCK IN SHARE MODE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    ecritures.dedup();
    for paquet in ecritures.chunks(PAQUET) {
        let mut qb: QueryBuilder<MySql> =
            QueryBuilder::new("SELECT id FROM journal_entries WHERE company_id = ");
        qb.push_bind(company_id).push(" AND id IN (");
        let mut sep = qb.separated(", ");
        for e in paquet {
            sep.push_bind(*e);
        }
        qb.push(") ORDER BY id FOR UPDATE");
        let _: Vec<(i64,)> = qb
            .build_query_as()
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
    }
    Ok(v)
}

/// Pose le dépôt d'un brouillon (`Draft → Filed`), à appeler après
/// [`lock_for_filing_in_tx`] dans la même transaction, **sans s'y fier** : la
/// ligne est relue `FOR UPDATE` et le statut ne change que par un
/// `UPDATE … WHERE status = 'draft'` vérifié — un appel rejoué rend
/// [`RefusDecompte::DejaDepose`], jamais un second dépôt. Pour un rectificatif,
/// la version remplacée passe **d'abord** `Reopened → Superseded` (même année et
/// période ; [`RefusDecompte::NonCorrigeable`] sinon), **puis** le brouillon
/// `Filed` : l'ordre tient l'unicité partielle. `filed_at` vient de l'appelant.
pub async fn mark_filed_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    user_id: i64,
    filed_at: NaiveDateTime,
    xml_sha256: Option<&str>,
) -> Result<VatReturnRecord, DbError> {
    let v = relire_pour_maj(tx, company_id, id).await?;
    let status = v.status()?;
    if status != VatReturnStatus::Draft || !status.peut_passer_a(VatReturnStatus::Filed) {
        return Err(refus(RefusDecompte::DejaDepose {
            existing_id: v.id,
            status,
            revision: v.revision,
        }));
    }
    if let Some(sid) = v.supersedes_id {
        let ancienne = relire_pour_maj(tx, company_id, sid).await?;
        let st = ancienne.status()?;
        if !st.peut_passer_a(VatReturnStatus::Superseded)
            || ancienne.year != v.year
            || ancienne.period != v.period
        {
            return Err(refus(RefusDecompte::NonCorrigeable {
                status: Some(st),
                kind: Some(ancienne.kind()?),
                revision: Some(ancienne.revision),
            }));
        }
        let r = sqlx::query(
            "UPDATE vat_returns SET status = ?, version = version + 1 \
             WHERE id = ? AND company_id = ? AND status = ?",
        )
        .bind(VatReturnStatus::Superseded.as_str())
        .bind(sid)
        .bind(company_id)
        .bind(VatReturnStatus::Reopened.as_str())
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
        if r.rows_affected() != 1 {
            return Err(DbError::Invariant(format!(
                "vat_returns {sid} : version rouverte verrouillée non remplacée"
            )));
        }
    }
    let r = sqlx::query(
        "UPDATE vat_returns SET status = ?, filed_at = ?, filed_by = ?, xml_sha256 = ?, \
         version = version + 1 WHERE id = ? AND company_id = ? AND status = ?",
    )
    .bind(VatReturnStatus::Filed.as_str())
    .bind(filed_at)
    .bind(user_id)
    .bind(xml_sha256)
    .bind(id)
    .bind(company_id)
    .bind(VatReturnStatus::Draft.as_str())
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(refus(RefusDecompte::DejaDepose {
            existing_id: v.id,
            status,
            revision: v.revision,
        }));
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Rouvre un décompte déposé (`Filed → Reopened`, `lock_for_update_in_tx`
/// d'abord) : [`controler_reouverture`] (un `filed` de genre `initial` ou
/// `correction` seulement), version, motif non blanc
/// ([`RefusDecompte::MotifRequis`] sinon ; la route le refuse avant en `400`).
/// `reopened_at` vient de l'appelant. Sur une version `filed` **regelée par une
/// concordance** (C-0-16, C-0-12), elle **remplace** les trois colonnes de
/// réouverture que la regel avait laissées ; la première réouverture reste à
/// l'audit (84-4a). Le rôle Administrateur est contrôlé par la route.
#[allow(clippy::too_many_arguments)]
pub async fn mark_reopened_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
    user_id: i64,
    reopened_at: NaiveDateTime,
    reason: &str,
) -> Result<VatReturnRecord, DbError> {
    let v = lock_for_update_in_tx(tx, company_id, id).await?;
    let status = v.status()?;
    controler_reouverture(status, v.kind()?).map_err(refus)?;
    if v.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    if reason.trim().is_empty() {
        return Err(refus(RefusDecompte::MotifRequis));
    }
    let r = sqlx::query(
        "UPDATE vat_returns SET status = ?, reopened_at = ?, reopened_by = ?, \
         reopen_reason = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND status = ? AND version = ?",
    )
    .bind(VatReturnStatus::Reopened.as_str())
    .bind(reopened_at)
    .bind(user_id)
    .bind(reason)
    .bind(id)
    .bind(company_id)
    .bind(VatReturnStatus::Filed.as_str())
    .bind(expected_version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(DbError::OptimisticLockConflict);
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Regèle les versions encore rouvertes d'une année au dépôt de sa concordance
/// annuelle (`Reopened → Filed`, C-0-16). Appelée par 84-5 seule, **après**
/// [`lock_for_filing_in_tx`] du décompte `annual` (dont le rang 4 a verrouillé
/// toutes les versions de l'année) et [`mark_filed_in_tx`], dans la même
/// transaction, **sans verrou neuf**.
///
/// `annual_id` est relu `FOR UPDATE` : absent ou d'une autre société →
/// `NotFound` ; genre autre qu'`annual` ou autre année →
/// [`RefusDecompte::GenreIncompatible`] ; concordance non déposée →
/// [`RefusDecompte::Immuable`]. Les colonnes de réouverture et de dépôt restent
/// inchangées (historique ; borne `reopened_at > filed_at` du gel, 84-2). Rend
/// les versions regelées, relues après l'`UPDATE` (vide si aucune).
pub async fn mark_reopened_refiled_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    year: i32,
    annual_id: i64,
) -> Result<Vec<VatReturnRecord>, DbError> {
    let annuel = relire_pour_maj(tx, company_id, annual_id).await?;
    if annuel.kind()? != VatReturnKind::Annual || i32::from(annuel.year) != year {
        return Err(refus(RefusDecompte::GenreIncompatible));
    }
    let status = annuel.status()?;
    if status != VatReturnStatus::Filed {
        return Err(refus(RefusDecompte::Immuable { status }));
    }
    // Les identifiants AVANT l'UPDATE, qui ôte le statut qui les désigne.
    let ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM vat_returns WHERE company_id = ? AND year = ? AND period >= 1 \
         AND status = ? ORDER BY period, id FOR UPDATE",
    )
    .bind(company_id)
    .bind(year)
    .bind(VatReturnStatus::Reopened.as_str())
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    debug_assert!(VatReturnStatus::Reopened.peut_passer_a(VatReturnStatus::Filed));
    let r = sqlx::query(
        "UPDATE vat_returns SET status = ?, version = version + 1 \
         WHERE company_id = ? AND year = ? AND period >= 1 AND status = ?",
    )
    .bind(VatReturnStatus::Filed.as_str())
    .bind(company_id)
    .bind(year)
    .bind(VatReturnStatus::Reopened.as_str())
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != ids.len() as u64 {
        return Err(DbError::Invariant(format!(
            "regel de l'année {year} : {} versions lues, {} regelées",
            ids.len(),
            r.rows_affected()
        )));
    }
    let mut regelees = Vec::with_capacity(ids.len());
    for id in ids {
        regelees.push(relire_pour_maj(tx, company_id, id).await?);
    }
    Ok(regelees)
}

/// Un décompte de la société, ou `None`.
pub async fn find_by_id<'a, A>(
    acq: A,
    company_id: i64,
    id: i64,
) -> Result<Option<VatReturnRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnRecord>(&format!(
        "SELECT {COLONNES} FROM vat_returns WHERE id = ? AND company_id = ?"
    ))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Les décomptes d'une année, triés par `period`, `revision`, `id`.
pub async fn list_by_year<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
) -> Result<Vec<VatReturnRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnRecord>(&format!(
        "SELECT {COLONNES} FROM vat_returns WHERE company_id = ? AND year = ? \
         ORDER BY period, revision, id"
    ))
    .bind(company_id)
    .bind(year)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// La version déposée et non remplacée d'une période (`filed` ou `reopened` ;
/// au plus une, unicité `uq_vat_returns_slot`).
pub async fn find_current_for_period<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
    period: i32,
) -> Result<Option<VatReturnRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnRecord>(&format!(
        "SELECT {COLONNES} FROM vat_returns WHERE company_id = ? AND year = ? AND period = ? \
         AND status IN (?, ?)"
    ))
    .bind(company_id)
    .bind(year)
    .bind(period)
    .bind(VatReturnStatus::Filed.as_str())
    .bind(VatReturnStatus::Reopened.as_str())
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Les lignes comptées d'un décompte, triées par `entry_date`, `entry_number`,
/// `journal_entry_line_id`, `form_box` (`NULL` en dernier), `rate` décroissant ;
/// vide pour un décompte d'une autre société.
pub async fn list_lines<'a, A>(
    acq: A,
    company_id: i64,
    vat_return_id: i64,
) -> Result<Vec<VatReturnLineRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnLineRecord>(&format!(
        "SELECT {COLONNES_LIGNES} FROM vat_return_lines \
         WHERE vat_return_id = ? AND company_id = ? \
         ORDER BY entry_date, entry_number, journal_entry_line_id, form_box IS NULL, form_box, \
         rate IS NULL, rate DESC, id"
    ))
    .bind(vat_return_id)
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Tous les décomptes d'une société, triés par `id` (export de souveraineté).
pub async fn list_all_by_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<Vec<VatReturnRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnRecord>(&format!(
        "SELECT {COLONNES} FROM vat_returns WHERE company_id = ? ORDER BY id"
    ))
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Toutes les lignes comptées d'une société, triées par `id` (export).
pub async fn list_all_lines_by_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<Vec<VatReturnLineRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnLineRecord>(&format!(
        "SELECT {COLONNES_LIGNES} FROM vat_return_lines WHERE company_id = ? ORDER BY id"
    ))
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Toutes les pièces d'une société, triées par `id` (export).
pub async fn list_all_documents_by_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<Vec<VatReturnDocumentRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnDocumentRecord>(&format!(
        "SELECT {COLONNES_PIECES} FROM vat_return_documents WHERE company_id = ? ORDER BY id"
    ))
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)
}
