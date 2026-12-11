//! Data pack loader (S-4, FR-044): valid packs, load order, `replaces`, and
//! faulty packs that fail as a whole without a crash while the others load.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use openairside_core::datapack::{
    self, BASE_PACK_ID, Catalog, LoadOutcome, MAX_LIST_LEN, PackFolder, PackReport, PackSource,
    PackState, code, game_version,
    model::{Effect, Placement},
};
use openairside_core::text::ParamValue;

/// A temporary folder, removed on drop (no extra crate, ADR-025).
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "openairside-datapacks-{}-{name}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp dir");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// Writes `text` to `rel`, creating folders.
    fn write(&self, rel: &str, text: &str) {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("create folders");
        fs::write(path, text).expect("write file");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn manifest(id: &str, version: &str, deps: &[(&str, &str)]) -> String {
    let deps: Vec<String> = deps
        .iter()
        .map(|(id, range)| format!(r#"{{"id": "{id}", "version": "{range}"}}"#))
        .collect();
    format!(
        r#"{{"id": "{id}", "name": "Pack {id}", "version": "{version}", "format": 1,
            "game": ">=0.0.0", "dependencies": [{}]}}"#,
        deps.join(", ")
    )
}

fn objects(entries: &[&str]) -> String {
    format!(r#"{{"objects": [{}]}}"#, entries.join(", "))
}

fn area(id: &str) -> String {
    format!(
        r#"{{"id": "{id}", "name": "object.{id}", "placement": {{"kind": "area"}}, "effect": {{"kind": "floor"}}}}"#
    )
}

/// Writes a pack `id` with the given object entries into `dir/folder`.
fn pack(dir: &TempDir, folder: &str, manifest_text: &str, entries: &[&str]) {
    dir.write(&format!("{folder}/manifest.json"), manifest_text);
    dir.write(&format!("{folder}/objects/main.json"), &objects(entries));
}

/// The base pack of the repository plus the user packs in `user`.
fn load_with_base(user: &TempDir, active: &[&str]) -> LoadOutcome {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content/base");
    let folders = datapack::discover(Some(&base), Some(user.path()));
    let active: Vec<String> = active.iter().map(|s| (*s).to_owned()).collect();
    datapack::load(&folders, &active, &game_version())
}

/// Only the user packs (no base pack).
fn load_user(user: &TempDir, active: &[&str]) -> LoadOutcome {
    let folders = datapack::discover(None, Some(user.path()));
    let active: Vec<String> = active.iter().map(|s| (*s).to_owned()).collect();
    datapack::load(&folders, &active, &game_version())
}

fn report<'a>(outcome: &'a LoadOutcome, folder: &str) -> &'a PackReport {
    outcome
        .reports
        .iter()
        .find(|r| r.folder == folder)
        .unwrap_or_else(|| panic!("no report for {folder}"))
}

fn codes(report: &PackReport) -> Vec<&str> {
    report
        .errors
        .iter()
        .map(|e| e.reason.code.as_str())
        .collect()
}

fn ids(catalog: &Catalog) -> Vec<&str> {
    catalog.object_ids().collect()
}

#[test]
fn base_pack_of_the_repository_loads() {
    let user = TempDir::new("base");
    let outcome = load_with_base(&user, &[]);
    let base = &outcome.reports[0];
    assert_eq!(base.source, PackSource::Base);
    assert_eq!(base.id.as_deref(), Some(BASE_PACK_ID));
    assert_eq!(base.state, PackState::Active, "{:?}", base.errors);
    // 7 objects plus the language entries and texts of `lang/` (ADR-031).
    let languages = outcome.languages.list();
    let texts: u32 = languages.iter().map(|l| l.keys).sum();
    assert_eq!(
        base.entries,
        7 + texts + u32::try_from(languages.len()).expect("few")
    );
    assert!(!outcome.catalog.base_failed());
    assert_eq!(
        ids(&outcome.catalog),
        [
            "base:bench",
            "base:delivery_point",
            "base:floor_concrete",
            "base:marking_avoid",
            "base:marking_clear",
            "base:marking_preferred",
            "base:wall_concrete"
        ]
    );
    let bench = outcome.catalog.object("base:bench").expect("bench");
    assert_eq!(bench.placement, Placement::Single { width: 4, depth: 2 });
    assert_eq!(bench.name, "object.bench");
    // Work in game minutes (ADR-045): defaults of floor, wall and object.
    let work = |id: &str| outcome.catalog.object(id).expect(id).work;
    assert_eq!(
        [
            work("base:floor_concrete"),
            work("base:wall_concrete"),
            work("base:bench")
        ],
        [1, 3, 10]
    );
    let delivery = outcome
        .catalog
        .object("base:delivery_point")
        .expect("delivery point");
    assert_eq!(delivery.effect, Some(Effect::DeliveryPoint { workers: 10 }));
    assert_eq!((delivery.blocks, delivery.work), (false, 0));
}

#[test]
fn user_packs_load_only_when_active_and_after_their_dependencies() {
    let user = TempDir::new("order");
    pack(
        &user,
        "a-first",
        &manifest("addon", "1.0.0", &[("library", "^2.1")]),
        &[&area("hall")],
    );
    pack(
        &user,
        "b-second",
        &manifest("library", "2.3.0", &[("base", "*")]),
        &[&area("tile")],
    );
    pack(
        &user,
        "c-idle",
        &manifest("idle", "1.0.0", &[]),
        &[&area("x")],
    );
    // The player lists the add-on before its library.
    let outcome = load_with_base(&user, &["addon", "library"]);
    for folder in ["a-first", "b-second"] {
        let r = report(&outcome, folder);
        assert_eq!(r.state, PackState::Active, "{folder}: {:?}", r.errors);
    }
    assert_eq!(report(&outcome, "c-idle").state, PackState::Inactive);
    assert!(outcome.catalog.object("addon:hall").is_some());
    assert!(outcome.catalog.object("library:tile").is_some());
    assert!(outcome.catalog.object("idle:x").is_none());
}

#[test]
fn replaces_redirects_the_target_to_the_replacing_entry() {
    let user = TempDir::new("replace");
    let wide = r#"{"id": "wide_bench", "name": "object.wide_bench",
        "placement": {"kind": "single", "width": 6, "depth": 2}, "replaces": "base:bench"}"#;
    pack(
        &user,
        "benches",
        &manifest("benches", "1.0.0", &[("base", "^0")]),
        &[wide],
    );
    let outcome = load_with_base(&user, &["benches"]);
    assert_eq!(report(&outcome, "benches").state, PackState::Active);
    let bench = outcome.catalog.object("base:bench").expect("bench");
    assert_eq!(bench.id, "benches:wide_bench");
}

#[test]
fn replace_errors_and_conflicts_fail_the_later_pack() {
    let user = TempDir::new("replace-errors");
    let replace = |id: &str, target: &str| {
        format!(
            r#"{{"id": "{id}", "name": "object.{id}", "placement": {{"kind": "area"}},
                "effect": {{"kind": "floor"}}, "replaces": "{target}"}}"#
        )
    };
    pack(
        &user,
        "one",
        &manifest("one", "1.0.0", &[("base", "*")]),
        &[&replace("a", "base:floor_concrete")],
    );
    pack(
        &user,
        "two",
        &manifest("two", "1.0.0", &[("base", "*")]),
        &[&replace("b", "base:floor_concrete")],
    );
    pack(
        &user,
        "three",
        &manifest("three", "1.0.0", &[]),
        &[&replace("c", "base:wall_concrete")],
    );
    pack(
        &user,
        "four",
        &manifest("four", "1.0.0", &[("base", "*")]),
        &[&replace("d", "base:missing"), &replace("e", "nocolon")],
    );
    let outcome = load_with_base(&user, &["one", "two", "three", "four"]);
    assert_eq!(report(&outcome, "one").state, PackState::Active);
    let two = report(&outcome, "two");
    assert_eq!(codes(two), [code::REPLACE_CONFLICT]);
    assert_eq!(
        two.errors[0].reason.params.get("by"),
        Some(&ParamValue::Text("one:a".into()))
    );
    assert_eq!(two.errors[0].path.as_deref(), Some("objects[0].replaces"));
    assert_eq!(codes(report(&outcome, "three")), [code::REPLACE_TARGET]);
    assert_eq!(
        codes(report(&outcome, "four")),
        [code::REPLACE_TARGET, code::INVALID_ID]
    );
    // Nothing of the failed packs reached the catalog.
    assert!(outcome.catalog.object("two:b").is_none());
    assert_eq!(
        outcome
            .catalog
            .object("base:floor_concrete")
            .map(|o| o.id.as_str()),
        Some("one:a")
    );
}

#[test]
fn syntax_and_structure_errors_name_file_line_column_and_path() {
    let user = TempDir::new("structure");
    user.write("syntax/manifest.json", &manifest("syntax", "1.0.0", &[]));
    user.write(
        "syntax/objects/broken.json",
        "{\n  \"objects\": [\n    {\"id\": }\n  ]\n}",
    );
    pack(
        &user,
        "unknown",
        &manifest("unknown", "1.0.0", &[]),
        &[r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "colour": 3}"#],
    );
    pack(
        &user,
        "wrongtype",
        &manifest("wrongtype", "1.0.0", &[]),
        &[r#"{"id": "a", "name": "n", "placement": {"kind": "single", "width": 2.5, "depth": 2}}"#],
    );
    let outcome = load_user(&user, &["syntax", "unknown", "wrongtype"]);
    let syntax = report(&outcome, "syntax");
    assert_eq!(codes(syntax), [code::SYNTAX_ERROR]);
    let err = &syntax.errors[0];
    assert_eq!(err.file.as_deref(), Some("objects/broken.json"));
    assert_eq!((err.line, err.column), (Some(3), Some(12)));
    let unknown = &report(&outcome, "unknown").errors[0];
    assert_eq!(unknown.reason.code, code::INVALID_STRUCTURE);
    assert_eq!(unknown.path.as_deref(), Some("objects[0].colour"));
    assert!(matches!(
        unknown.reason.params.get("detail"),
        Some(ParamValue::Text(t)) if t.contains("unknown field `colour`")
    ));
    let wrong = &report(&outcome, "wrongtype").errors[0];
    assert_eq!(wrong.reason.code, code::INVALID_STRUCTURE);
    assert!(
        wrong
            .path
            .as_deref()
            .is_some_and(|p| p.starts_with("objects[0].placement"))
    );
}

#[test]
fn effect_and_blocks_follow_the_placement() {
    use openairside_core::build::grid::AreaKind;
    let user = TempDir::new("effects");
    pack(
        &user,
        "good",
        &manifest("good", "1.0.0", &[]),
        &[
            r#"{"id": "road", "name": "n", "placement": {"kind": "area"},
                "effect": {"kind": "floor", "areaKind": "road", "cost": 20}}"#,
            r#"{"id": "plain", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "floor"}}"#,
            r#"{"id": "wall", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "wall"}}"#,
            r#"{"id": "plant", "name": "n", "placement": {"kind": "single", "width": 2, "depth": 2}, "blocks": false}"#,
            r#"{"id": "desk", "name": "n", "placement": {"kind": "single", "width": 2, "depth": 2}}"#,
        ],
    );
    let bad = |name: &str, entry: &str| {
        pack(&user, name, &manifest(name, "1.0.0", &[]), &[entry]);
    };
    bad(
        "noeffect",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}}"#,
    );
    bad(
        "singleeffect",
        r#"{"id": "a", "name": "n", "placement": {"kind": "single", "width": 2, "depth": 2}, "effect": {"kind": "wall"}}"#,
    );
    bad(
        "areablocks",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "wall"}, "blocks": true}"#,
    );
    bad(
        "wallcost",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "wall", "cost": 5}}"#,
    );
    bad(
        "cost0",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "floor", "cost": 0}}"#,
    );
    bad(
        "cost41",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "floor", "cost": 41}}"#,
    );
    bad(
        "unknownkind",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "stairs"}}"#,
    );
    bad(
        "unknownarea",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "floor", "areaKind": "lava"}}"#,
    );
    let all = [
        "good",
        "noeffect",
        "singleeffect",
        "areablocks",
        "wallcost",
        "cost0",
        "cost41",
        "unknownkind",
        "unknownarea",
    ];
    let outcome = load_user(&user, &all);
    assert_eq!(
        report(&outcome, "good").state,
        PackState::Active,
        "{:?}",
        report(&outcome, "good").errors
    );
    let catalog = &outcome.catalog;
    let road = catalog.object("good:road").expect("road");
    assert_eq!(
        road.effect,
        Some(Effect::Floor {
            area_kind: AreaKind::Road,
            cost: 20
        })
    );
    assert!(!road.blocks);
    assert_eq!(
        catalog.object("good:plain").and_then(|o| o.effect),
        Some(Effect::Floor {
            area_kind: AreaKind::PublicWalk,
            cost: 10
        })
    );
    assert_eq!(
        catalog.object("good:wall").and_then(|o| o.effect),
        Some(Effect::Wall {})
    );
    assert!(!catalog.object("good:plant").expect("plant").blocks);
    let desk = catalog.object("good:desk").expect("desk");
    assert!(desk.blocks && desk.effect.is_none());
    // Order of the catalog: the index is the position by full id.
    assert_eq!(catalog.index_of("good:desk"), Some(0));
    assert_eq!(catalog.id_at(1), Some("good:plain"));

    let path_of = |name: &str| -> (String, Option<String>) {
        let err = &report(&outcome, name).errors[0];
        (err.reason.code.clone(), err.path.clone())
    };
    let structure = code::INVALID_STRUCTURE.to_owned();
    let value = code::INVALID_VALUE.to_owned();
    assert_eq!(
        path_of("noeffect"),
        (structure.clone(), Some("objects[0]".into()))
    );
    assert_eq!(
        path_of("singleeffect"),
        (structure.clone(), Some("objects[0].effect".into()))
    );
    assert_eq!(
        path_of("areablocks"),
        (structure.clone(), Some("objects[0].blocks".into()))
    );
    assert_eq!(
        path_of("wallcost"),
        (structure.clone(), Some("objects[0].effect.cost".into()))
    );
    assert_eq!(
        path_of("cost0"),
        (value.clone(), Some("objects[0].effect.cost".into()))
    );
    assert_eq!(
        path_of("cost41"),
        (value, Some("objects[0].effect.cost".into()))
    );
    for name in ["unknownkind", "unknownarea"] {
        let (code, path) = path_of(name);
        assert_eq!(code, structure, "{name}");
        assert!(
            path.is_some_and(|p| p.starts_with("objects[0].effect")),
            "{name}"
        );
    }
}

#[test]
fn marking_effect_requires_an_area_and_a_valid_marking_only() {
    use openairside_core::build::grid::Marking;
    let user = TempDir::new("marking-effects");
    let good = r#"{"id":"a","name":"n","placement":{"kind":"area"},"effect":{"kind":"marking","marking":"avoid"}}"#;
    let cases = [
        ("goodmark", good),
        (
            "missingmark",
            r#"{"id":"a","name":"n","placement":{"kind":"area"},"effect":{"kind":"marking"}}"#,
        ),
        (
            "badmark",
            r#"{"id":"a","name":"n","placement":{"kind":"area"},"effect":{"kind":"marking","marking":"unknown"}}"#,
        ),
        (
            "markcost",
            r#"{"id":"a","name":"n","placement":{"kind":"area"},"effect":{"kind":"marking","marking":"avoid","cost":7}}"#,
        ),
        (
            "singlemark",
            r#"{"id":"a","name":"n","placement":{"kind":"single","width":1,"depth":1},"effect":{"kind":"marking","marking":"avoid"}}"#,
        ),
        (
            "floormark",
            r#"{"id":"a","name":"n","placement":{"kind":"area"},"effect":{"kind":"floor","marking":"avoid"}}"#,
        ),
    ];
    for (name, entry) in cases {
        pack(&user, name, &manifest(name, "1.0.0", &[]), &[entry]);
    }
    let names: Vec<_> = cases.iter().map(|(name, _)| *name).collect();
    let outcome = load_user(&user, &names);
    assert_eq!(report(&outcome, "goodmark").state, PackState::Active);
    assert_eq!(
        outcome.catalog.object("goodmark:a").unwrap().effect,
        Some(Effect::Marking {
            marking: Marking::Avoid
        })
    );
    for name in [
        "missingmark",
        "badmark",
        "markcost",
        "singlemark",
        "floormark",
    ] {
        assert_ne!(report(&outcome, name).state, PackState::Active, "{name}");
    }
}

#[test]
fn delivery_points_and_work_follow_the_effect() {
    let user = TempDir::new("delivery");
    pack(
        &user,
        "good",
        &manifest("good", "1.0.0", &[]),
        &[
            r#"{"id": "yard", "name": "n", "placement": {"kind": "single", "width": 4, "depth": 4},
                "effect": {"kind": "deliveryPoint", "workers": 3}}"#,
            r#"{"id": "depot", "name": "n", "placement": {"kind": "single", "width": 4, "depth": 4},
                "effect": {"kind": "deliveryPoint"}}"#,
            r#"{"id": "slow", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "wall"}, "work": 1440}"#,
            r#"{"id": "desk", "name": "n", "placement": {"kind": "single", "width": 2, "depth": 2}, "work": 1}"#,
        ],
    );
    let bad = |name: &str, entry: &str| {
        pack(&user, name, &manifest(name, "1.0.0", &[]), &[entry]);
    };
    let single = r#""placement": {"kind": "single", "width": 2, "depth": 2}"#;
    bad(
        "areadelivery",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "deliveryPoint"}}"#,
    );
    bad(
        "deliveryblocks",
        &format!(
            r#"{{"id": "a", "name": "n", {single}, "effect": {{"kind": "deliveryPoint"}}, "blocks": false}}"#
        ),
    );
    bad(
        "deliverywork",
        &format!(
            r#"{{"id": "a", "name": "n", {single}, "effect": {{"kind": "deliveryPoint"}}, "work": 5}}"#
        ),
    );
    bad(
        "workers0",
        &format!(
            r#"{{"id": "a", "name": "n", {single}, "effect": {{"kind": "deliveryPoint", "workers": 0}}}}"#
        ),
    );
    bad(
        "workers65",
        &format!(
            r#"{{"id": "a", "name": "n", {single}, "effect": {{"kind": "deliveryPoint", "workers": 65}}}}"#
        ),
    );
    bad(
        "floorworkers",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "floor", "workers": 2}}"#,
    );
    bad(
        "deliverycost",
        &format!(
            r#"{{"id": "a", "name": "n", {single}, "effect": {{"kind": "deliveryPoint", "cost": 2}}}}"#
        ),
    );
    bad(
        "work0",
        r#"{"id": "a", "name": "n", "placement": {"kind": "area"}, "effect": {"kind": "floor"}, "work": 0}"#,
    );
    bad(
        "work1441",
        &format!(r#"{{"id": "a", "name": "n", {single}, "work": 1441}}"#),
    );
    let failing = [
        ("areadelivery", code::INVALID_STRUCTURE, "objects[0].effect"),
        (
            "deliveryblocks",
            code::INVALID_STRUCTURE,
            "objects[0].blocks",
        ),
        ("deliverywork", code::INVALID_STRUCTURE, "objects[0].work"),
        ("workers0", code::INVALID_VALUE, "objects[0].effect.workers"),
        (
            "workers65",
            code::INVALID_VALUE,
            "objects[0].effect.workers",
        ),
        (
            "floorworkers",
            code::INVALID_STRUCTURE,
            "objects[0].effect.workers",
        ),
        (
            "deliverycost",
            code::INVALID_STRUCTURE,
            "objects[0].effect.cost",
        ),
        ("work0", code::INVALID_VALUE, "objects[0].work"),
        ("work1441", code::INVALID_VALUE, "objects[0].work"),
    ];
    let mut all = vec!["good"];
    all.extend(failing.iter().map(|(name, _, _)| *name));
    let outcome = load_user(&user, &all);
    assert_eq!(
        report(&outcome, "good").state,
        PackState::Active,
        "{:?}",
        report(&outcome, "good").errors
    );
    let catalog = &outcome.catalog;
    let yard = catalog.object("good:yard").expect("yard");
    assert_eq!(yard.effect, Some(Effect::DeliveryPoint { workers: 3 }));
    assert!(!yard.blocks, "workers stand on a delivery point");
    assert_eq!(
        catalog.object("good:depot").and_then(|o| o.effect),
        Some(Effect::DeliveryPoint { workers: 10 })
    );
    assert_eq!(catalog.object("good:slow").map(|o| o.work), Some(1440));
    assert_eq!(catalog.object("good:desk").map(|o| o.work), Some(1));
    for (name, code, path) in failing {
        let report = report(&outcome, name);
        assert_eq!(report.state, PackState::Failed, "{name}");
        let err = &report.errors[0];
        assert_eq!(
            (err.reason.code.as_str(), err.path.as_deref()),
            (code, Some(path)),
            "{name}"
        );
    }
}

#[test]
fn stage_two_checks_ids_values_and_duplicates_across_files() {
    let user = TempDir::new("stage2");
    user.write("p/manifest.json", &manifest("ppp", "1.0.0", &[]));
    user.write("p/objects/a.json", &objects(&[&area("dup"), &area("Bad")]));
    user.write(
        "p/objects/b.json",
        &objects(&[
            &area("dup"),
            r#"{"id": "odd", "name": " ", "placement": {"kind": "single", "width": 3, "depth": 2048}}"#,
        ]),
    );
    let outcome = load_user(&user, &["ppp"]);
    let r = report(&outcome, "p");
    assert_eq!(r.state, PackState::Failed);
    let found: Vec<(&str, Option<&str>, Option<&str>)> = r
        .errors
        .iter()
        .map(|e| (e.reason.code.as_str(), e.file.as_deref(), e.path.as_deref()))
        .collect();
    assert_eq!(
        found,
        [
            (
                code::INVALID_ID,
                Some("objects/a.json"),
                Some("objects[1].id")
            ),
            (
                code::DUPLICATE_ID,
                Some("objects/b.json"),
                Some("objects[0].id")
            ),
            (
                code::INVALID_VALUE,
                Some("objects/b.json"),
                Some("objects[1].name")
            ),
            (
                code::INVALID_VALUE,
                Some("objects/b.json"),
                Some("objects[1].placement.width")
            ),
            (
                code::INVALID_VALUE,
                Some("objects/b.json"),
                Some("objects[1].placement.depth")
            ),
        ]
    );
    assert_eq!(outcome.catalog.object_count(), 0);
}

#[test]
fn manifest_errors_fail_the_pack() {
    let user = TempDir::new("manifest");
    let cases = [
        (
            "bad-id",
            r#"{"id": "X", "name": "n", "version": "1.0.0", "format": 1, "game": "*"}"#,
            code::INVALID_ID,
        ),
        (
            "bad-version",
            r#"{"id": "bad", "name": "n", "version": "1", "format": 1, "game": "*"}"#,
            code::INVALID_VERSION,
        ),
        (
            "bad-range",
            r#"{"id": "bad", "name": "n", "version": "1.0.0", "format": 1, "game": "~>1"}"#,
            code::INVALID_VERSION,
        ),
        (
            "newer",
            r#"{"id": "newer", "name": "n", "version": "1.0.0", "format": 2, "game": "*"}"#,
            code::FORMAT_TOO_NEW,
        ),
        (
            "zero",
            r#"{"id": "zero", "name": "n", "version": "1.0.0", "format": 0, "game": "*"}"#,
            code::FORMAT_UNSUPPORTED,
        ),
        (
            "future-game",
            r#"{"id": "future", "name": "n", "version": "1.0.0", "format": 1, "game": ">=9.0.0"}"#,
            code::GAME_VERSION,
        ),
        (
            "self",
            r#"{"id": "self", "name": "n", "version": "1.0.0", "format": 1, "game": "*", "dependencies": [{"id": "self", "version": "*"}]}"#,
            code::DEPENDENCY_CYCLE,
        ),
        (
            "missing-field",
            r#"{"id": "miss", "name": "n", "version": "1.0.0", "game": "*"}"#,
            code::INVALID_STRUCTURE,
        ),
    ];
    for (folder, text, _) in cases {
        user.write(&format!("{folder}/manifest.json"), text);
    }
    fs::create_dir_all(user.path().join("no-manifest/objects")).expect("folder");
    let outcome = load_user(&user, &[]);
    for (folder, _, expected) in cases {
        let r = report(&outcome, folder);
        assert_eq!(r.state, PackState::Failed, "{folder}");
        assert_eq!(codes(r), [expected], "{folder}");
        assert_eq!(r.errors[0].file.as_deref(), Some("manifest.json"));
    }
    assert_eq!(
        codes(report(&outcome, "no-manifest")),
        [code::MANIFEST_MISSING]
    );
}

#[test]
fn dependency_problems_fail_the_pack_and_its_dependents() {
    let user = TempDir::new("deps");
    let simple = |dir: &str, id: &str, deps: &[(&str, &str)]| {
        pack(&user, dir, &manifest(id, "1.0.0", deps), &[&area("x")]);
    };
    simple("missing", "needs-ghost", &[("ghost", "*")]);
    simple("inactive", "needs-idle", &[("idle", "*")]);
    simple("idle", "idle", &[]);
    simple("version", "needs-new", &[("idle-two", ">=2")]);
    simple("idle-two", "idle-two", &[]);
    simple("cycle-a", "cyc-a", &[("cyc-b", "*")]);
    simple("cycle-b", "cyc-b", &[("cyc-a", "*")]);
    simple("behind-cycle", "behind", &[("cyc-a", "*")]);
    user.write("broken/manifest.json", &manifest("broken", "1.0.0", &[]));
    user.write("broken/objects/main.json", "not json");
    simple("on-broken", "on-broken", &[("broken", "*")]);
    simple("chain", "chain", &[("needs-ghost", "*")]);
    let active = [
        "needs-ghost",
        "needs-idle",
        "needs-new",
        "idle-two",
        "cyc-a",
        "cyc-b",
        "behind",
        "broken",
        "on-broken",
        "chain",
    ];
    let outcome = load_user(&user, &active);
    let expect = |folder: &str, wanted: &str| {
        let r = report(&outcome, folder);
        assert_eq!(r.state, PackState::Failed, "{folder}");
        assert_eq!(codes(r), [wanted], "{folder}");
    };
    expect("missing", code::DEPENDENCY_MISSING);
    expect("inactive", code::DEPENDENCY_INACTIVE);
    expect("version", code::DEPENDENCY_VERSION);
    expect("cycle-a", code::DEPENDENCY_CYCLE);
    expect("cycle-b", code::DEPENDENCY_CYCLE);
    expect("behind-cycle", code::DEPENDENCY_FAILED);
    expect("broken", code::SYNTAX_ERROR);
    expect("on-broken", code::DEPENDENCY_FAILED);
    expect("chain", code::DEPENDENCY_FAILED);
    assert_eq!(report(&outcome, "idle").state, PackState::Inactive);
    assert_eq!(report(&outcome, "idle-two").state, PackState::Active);
    assert_eq!(ids(&outcome.catalog), ["idle-two:x"]);
}

#[test]
fn a_second_folder_with_the_same_id_fails() {
    let user = TempDir::new("duplicate");
    pack(
        &user,
        "copy-a",
        &manifest("same", "1.0.0", &[]),
        &[&area("x")],
    );
    pack(
        &user,
        "copy-b",
        &manifest("same", "2.0.0", &[]),
        &[&area("x")],
    );
    pack(
        &user,
        "fake-base",
        &manifest("base", "9.0.0", &[]),
        &[&area("x")],
    );
    let outcome = load_with_base(&user, &["same", "base"]);
    assert_eq!(report(&outcome, "copy-a").state, PackState::Active);
    assert_eq!(codes(report(&outcome, "copy-b")), [code::DUPLICATE_PACK]);
    assert_eq!(codes(report(&outcome, "fake-base")), [code::DUPLICATE_PACK]);
    assert!(!outcome.catalog.base_failed());
}

#[test]
fn unknown_folders_later_kinds_and_nested_folders_are_refused() {
    let user = TempDir::new("folders");
    pack(&user, "p", &manifest("ppp", "1.0.0", &[]), &[&area("x")]);
    user.write("p/object/typo.json", "{}");
    user.write("p/aircraft/jets.json", "{}");
    user.write("p/objects/nested/deep.json", "{}");
    // Ignored: hidden entries, files in the root, non-JSON files.
    user.write("p/.DS_Store", "x");
    user.write("p/objects/.hidden.json", "not json");
    user.write("p/README.md", "# Pack");
    user.write("p/objects/notes.txt", "x");
    let outcome = load_user(&user, &["ppp"]);
    let r = report(&outcome, "p");
    let found: Vec<(&str, Option<&str>)> = r
        .errors
        .iter()
        .map(|e| (e.reason.code.as_str(), e.file.as_deref()))
        .collect();
    assert_eq!(
        found,
        [
            (code::KIND_NOT_SUPPORTED, Some("aircraft/")),
            (code::UNEXPECTED_ENTRY, Some("object/")),
            (code::UNEXPECTED_ENTRY, Some("objects/nested/")),
        ]
    );
    assert_eq!(
        r.errors[0].reason.params.get("step"),
        Some(&ParamValue::Text("3.6".into()))
    );
}

#[test]
fn json_limits_are_checked_before_parsing() {
    let user = TempDir::new("limits");
    let deep = format!("{}{}", "[".repeat(40), "]".repeat(40));
    user.write("deep/manifest.json", &manifest("deep", "1.0.0", &[]));
    user.write(
        "deep/objects/main.json",
        &format!(r#"{{"objects": {deep}}}"#),
    );
    let long_name = "n".repeat(4_097);
    pack(
        &user,
        "long",
        &manifest("long", "1.0.0", &[]),
        &[&format!(
            r#"{{"id": "a", "name": "{long_name}", "placement": {{"kind": "area"}}, "effect": {{"kind": "wall"}}}}"#
        )],
    );
    let many: Vec<String> = (0..=MAX_LIST_LEN).map(|i| area(&format!("e{i}"))).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    pack(&user, "many", &manifest("many", "1.0.0", &[]), &many);
    let outcome = load_user(&user, &["deep", "long", "many"]);
    let limit = |folder: &str| {
        let r = report(&outcome, folder);
        assert_eq!(codes(r), [code::LIMIT_EXCEEDED], "{folder}");
        match r.errors[0].reason.params.get("limit") {
            Some(ParamValue::Text(name)) => name.clone(),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(limit("deep"), "depth");
    assert_eq!(limit("long"), "stringChars");
    assert_eq!(limit("many"), "listLength");
    let many = &report(&outcome, "many").errors[0];
    assert_eq!(many.path.as_deref(), Some("objects[65536]"));
}

#[test]
fn entry_and_file_limits_of_a_pack() {
    let user = TempDir::new("pack-limits");
    // 100,001 entries in two files (each list within 65,536).
    user.write("entries/manifest.json", &manifest("entries", "1.0.0", &[]));
    for (file, range) in [("a", 0..50_000), ("b", 50_000..100_001)] {
        let list: Vec<String> = range.map(|i| area(&format!("e{i}"))).collect();
        let list: Vec<&str> = list.iter().map(String::as_str).collect();
        user.write(&format!("entries/objects/{file}.json"), &objects(&list));
    }
    // A file above 16 MB.
    user.write("big/manifest.json", &manifest("big", "1.0.0", &[]));
    let padding = " ".repeat(16 * 1024 * 1024);
    user.write(
        "big/objects/big.json",
        &format!(r#"{{"objects": []{padding}}}"#),
    );
    let outcome = load_user(&user, &["entries", "big"]);
    let entries = report(&outcome, "entries");
    assert_eq!(codes(entries), [code::LIMIT_EXCEEDED]);
    assert_eq!(entries.errors[0].file.as_deref(), Some("objects/b.json"));
    let big = report(&outcome, "big");
    assert_eq!(codes(big), [code::LIMIT_EXCEEDED]);
    assert_eq!(
        big.errors[0].reason.params.get("limit"),
        Some(&ParamValue::Text("fileBytes".into()))
    );
}

#[test]
fn at_most_256_packs_are_read() {
    let user = TempDir::new("count");
    for i in 0..300 {
        user.write(
            &format!("p{i:03}/manifest.json"),
            &manifest(&format!("p{i:03}"), "1.0.0", &[]),
        );
    }
    let outcome = load_user(&user, &[]);
    assert_eq!(outcome.reports.len(), 257);
    assert_eq!(outcome.reports[255].state, PackState::Inactive);
    assert_eq!(codes(&outcome.reports[256]), [code::LIMIT_EXCEEDED]);
}

#[test]
fn byte_order_mark_and_schema_reference_are_accepted() {
    let user = TempDir::new("bom");
    user.write(
        "p/manifest.json",
        &format!("\u{feff}{}", manifest("bom", "1.0.0", &[])),
    );
    user.write(
        "p/objects/main.json",
        &format!(
            r#"{{"$schema": "../../schema/objects.schema.json", "objects": [{}]}}"#,
            area("x")
        ),
    );
    let outcome = load_user(&user, &["bom"]);
    assert_eq!(
        report(&outcome, "p").state,
        PackState::Active,
        "{:?}",
        report(&outcome, "p").errors
    );
}

#[test]
fn a_faulty_base_pack_is_reported_and_the_game_starts_without_it() {
    let base = TempDir::new("bad-base");
    base.write("manifest.json", "{");
    let folders = vec![PackFolder {
        path: base.path().to_path_buf(),
        source: PackSource::Base,
    }];
    let outcome = datapack::load(&folders, &[], &game_version());
    assert!(outcome.catalog.base_failed());
    assert_eq!(outcome.catalog.object_count(), 0);
    assert_eq!(codes(&outcome.reports[0]), [code::SYNTAX_ERROR]);
    // A missing base pack folder is reported the same way.
    let gone = vec![PackFolder {
        path: base.path().join("gone"),
        source: PackSource::Base,
    }];
    let outcome = datapack::load(&gone, &[], &game_version());
    assert!(outcome.catalog.base_failed());
    assert_eq!(codes(&outcome.reports[0]), [code::IO_ERROR]);
}

#[test]
fn reports_serialise_for_the_presentation() {
    let user = TempDir::new("serialise");
    user.write("p/manifest.json", "{");
    let outcome = load_user(&user, &[]);
    let json = serde_json::to_value(&outcome.reports[0]).expect("serialise");
    assert_eq!(json["folder"], "p");
    assert_eq!(json["source"], "user");
    assert_eq!(json["state"], "failed");
    assert_eq!(
        json["errors"][0]["reason"]["textKey"],
        "datapack.error.syntaxError"
    );
    assert_eq!(json["errorsOmitted"], 0);
}

#[cfg(unix)]
#[test]
fn links_are_refused() {
    use std::os::unix::fs::symlink;
    let user = TempDir::new("links");
    let outside = TempDir::new("outside");
    outside.write("secret.json", &objects(&[&area("x")]));
    pack(&user, "p", &manifest("ppp", "1.0.0", &[]), &[&area("y")]);
    symlink(
        outside.path().join("secret.json"),
        user.path().join("p/objects/link.json"),
    )
    .expect("symlink");
    pack(
        &user,
        "real",
        &manifest("real", "1.0.0", &[]),
        &[&area("y")],
    );
    symlink(user.path().join("real"), user.path().join("zz-linked-pack")).expect("symlink");
    let outcome = load_user(&user, &["ppp", "real"]);
    let r = report(&outcome, "p");
    assert_eq!(codes(r), [code::INVALID_PATH]);
    assert_eq!(r.errors[0].file.as_deref(), Some("objects/link.json"));
    assert_eq!(
        codes(report(&outcome, "zz-linked-pack")),
        [code::INVALID_PATH]
    );
    assert_eq!(report(&outcome, "real").state, PackState::Active);
}

#[cfg(unix)]
#[test]
fn reserved_names_are_refused_on_every_platform() {
    let user = TempDir::new("reserved");
    pack(&user, "p", &manifest("ppp", "1.0.0", &[]), &[&area("y")]);
    user.write("p/objects/nul.json", &objects(&[&area("z")]));
    user.write("p/objects/a:b.json", &objects(&[&area("z")]));
    let outcome = load_user(&user, &["ppp"]);
    let r = report(&outcome, "p");
    assert_eq!(codes(r), [code::INVALID_PATH, code::INVALID_PATH]);
}

// Findings of the separate review of step 2.4 (2026-10-18).

#[test]
fn a_newer_format_needs_a_newer_game_even_with_new_fields() {
    let user = TempDir::new("newer");
    user.write(
        "p/manifest.json",
        r#"{"id": "future", "name": "Future", "version": "2.0.0", "format": 2, "game": "*", "icon": "x.svg"}"#,
    );
    let outcome = load_user(&user, &["future"]);
    let r = report(&outcome, "p");
    assert_eq!(codes(r), [code::FORMAT_TOO_NEW]);
    assert_eq!(r.errors[0].path.as_deref(), Some("format"));
    assert_eq!((r.errors[0].line, r.errors[0].column), (Some(1), Some(66)));
    assert_eq!(r.id.as_deref(), Some("future"));
    assert_eq!(r.version.as_deref(), Some("2.0.0"));
}

#[test]
fn stage_two_errors_carry_line_and_column() {
    let user = TempDir::new("positions");
    user.write("p/manifest.json", "{\n  \"id\": \"ppp\", \"name\": \" \",\n  \"version\": \"1.0.0\", \"format\": 1, \"game\": \"*\"\n}");
    user.write("q/manifest.json", &manifest("qqq", "1.0.0", &[]));
    user.write(
        "q/objects/main.json",
        "{\"objects\": [\n  {\"id\": \"Bad\", \"name\": \"n\", \"placement\": {\"kind\": \"area\"}}\n]}",
    );
    let outcome = load_user(&user, &["ppp", "qqq"]);
    let name = &report(&outcome, "p").errors[0];
    assert_eq!(name.path.as_deref(), Some("name"));
    assert_eq!((name.line, name.column), (Some(2), Some(24)));
    let id = &report(&outcome, "q").errors[0];
    assert_eq!(id.path.as_deref(), Some("objects[0].id"));
    assert_eq!((id.line, id.column), (Some(2), Some(10)));
}

#[test]
fn placement_errors_name_the_exact_field() {
    let user = TempDir::new("placement");
    pack(
        &user,
        "p",
        &manifest("ppp", "1.0.0", &[]),
        &[
            r#"{"id": "a", "name": "n", "placement": {"kind": "single", "width": 70000, "depth": 2}}"#,
        ],
    );
    pack(
        &user,
        "q",
        &manifest("qqq", "1.0.0", &[]),
        &[
            r#"{"id": "a", "name": "n", "placement": {"kind": "single", "width": 2}}"#,
            r#"{"id": "b", "name": "n", "placement": {"kind": "area", "depth": 2}}"#,
            r#"{"id": "c", "name": "n", "placement": {"kind": "single", "width": 2, "depth": 2, "height": 4}}"#,
        ],
    );
    let outcome = load_user(&user, &["ppp", "qqq"]);
    let overflow = &report(&outcome, "p").errors[0];
    assert_eq!(overflow.reason.code, code::INVALID_STRUCTURE);
    assert_eq!(overflow.path.as_deref(), Some("objects[0].placement.width"));
    let q = report(&outcome, "q");
    let found: Vec<(&str, Option<&str>)> = q
        .errors
        .iter()
        .map(|e| (e.reason.code.as_str(), e.path.as_deref()))
        .collect();
    assert_eq!(
        found,
        [(code::INVALID_STRUCTURE, Some("objects[2].placement.height"))],
        "an unknown field stops stage 1 for the file"
    );
    // Without the unknown field, stage 2 names the missing and the surplus field.
    pack(
        &user,
        "q",
        &manifest("qqq", "1.0.0", &[]),
        &[
            r#"{"id": "a", "name": "n", "placement": {"kind": "single", "width": 2}}"#,
            r#"{"id": "b", "name": "n", "placement": {"kind": "area", "depth": 2}}"#,
        ],
    );
    let outcome = load_user(&user, &["qqq"]);
    let found: Vec<(&str, Option<&str>)> = report(&outcome, "q")
        .errors
        .iter()
        .map(|e| (e.reason.code.as_str(), e.path.as_deref()))
        .collect();
    assert_eq!(
        found,
        [
            (code::INVALID_STRUCTURE, Some("objects[0].placement")),
            (code::INVALID_STRUCTURE, Some("objects[1].placement.depth")),
        ]
    );
}

#[test]
fn a_pre_release_game_loads_packs_for_any_version() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content/base");
    let folders = datapack::discover(Some(&base), None);
    let pre = semver::Version::parse("0.1.0-alpha.1").expect("version");
    let outcome = datapack::load(&folders, &[], &pre);
    assert_eq!(outcome.reports[0].state, PackState::Active);
}

#[test]
fn the_base_id_is_reserved_even_if_the_base_pack_failed() {
    let base = TempDir::new("broken-base");
    base.write("manifest.json", "{");
    let user = TempDir::new("fake-base");
    pack(
        &user,
        "fake",
        &manifest("base", "1.0.0", &[]),
        &[&area("bench")],
    );
    let folders = datapack::discover(Some(base.path()), Some(user.path()));
    let outcome = datapack::load(&folders, &["base".to_owned()], &game_version());
    assert!(outcome.catalog.base_failed());
    assert_eq!(codes(report(&outcome, "fake")), [code::DUPLICATE_PACK]);
    assert!(outcome.catalog.object("base:bench").is_none());
}

#[test]
fn names_must_match_exactly_on_every_platform() {
    let user = TempDir::new("case");
    user.write("p/Manifest.json", &manifest("case", "1.0.0", &[]));
    pack(&user, "q", &manifest("qqq", "1.0.0", &[]), &[&area("x")]);
    user.write("q/objects/LOUD.JSON", &objects(&[&area("y")]));
    let outcome = load_user(&user, &["qqq"]);
    assert_eq!(codes(report(&outcome, "p")), [code::MANIFEST_MISSING]);
    let q = report(&outcome, "q");
    assert_eq!(codes(q), [code::UNEXPECTED_ENTRY]);
    assert_eq!(q.errors[0].file.as_deref(), Some("objects/LOUD.JSON"));
}

#[test]
fn a_folder_with_too_many_entries_is_not_listed() {
    let user = TempDir::new("entries-dir");
    pack(&user, "p", &manifest("ppp", "1.0.0", &[]), &[&area("x")]);
    for i in 0..10_000 {
        user.write(&format!("p/objects/note{i}.txt"), "");
    }
    let outcome = load_user(&user, &["ppp"]);
    let r = report(&outcome, "p");
    assert_eq!(codes(r), [code::LIMIT_EXCEEDED]);
    assert_eq!(r.errors[0].file.as_deref(), Some("objects/"));
}

#[cfg(unix)]
#[test]
fn hard_links_are_refused() {
    let user = TempDir::new("hardlink");
    let outside = TempDir::new("hardlink-outside");
    outside.write("secret.json", &objects(&[&area("x")]));
    pack(&user, "p", &manifest("ppp", "1.0.0", &[]), &[&area("y")]);
    fs::hard_link(
        outside.path().join("secret.json"),
        user.path().join("p/objects/link.json"),
    )
    .expect("hard link");
    let outcome = load_user(&user, &["ppp"]);
    let r = report(&outcome, "p");
    assert_eq!(codes(r), [code::INVALID_PATH]);
    assert_eq!(r.errors[0].file.as_deref(), Some("objects/link.json"));
}

/// Junctions need no special rights on Windows (`mklink /J`); this proves the
/// reparse-point check on the platform where it applies.
#[cfg(windows)]
#[test]
fn junctions_are_refused_on_windows() {
    let user = TempDir::new("junction");
    let outside = TempDir::new("junction-outside");
    outside.write("objects/secret.json", &objects(&[&area("x")]));
    pack(
        &user,
        "real",
        &manifest("real", "1.0.0", &[]),
        &[&area("y")],
    );
    user.write("p/manifest.json", &manifest("ppp", "1.0.0", &[]));
    // Paths from single components: a `/` inside a path would reach
    // mklink as a switch.
    let junction = |link: &Path, target: &Path| {
        let output = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .expect("run mklink");
        assert!(
            output.status.success(),
            "mklink /J {} {} failed: {} {}",
            link.display(),
            target.display(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    };
    // A kind folder that is a junction to a folder outside the pack.
    junction(
        &user.path().join("p").join("objects"),
        &outside.path().join("objects"),
    );
    // A pack folder that is a junction to another pack.
    junction(&user.path().join("zz-linked"), &user.path().join("real"));
    let outcome = load_user(&user, &["ppp", "real"]);
    let p = report(&outcome, "p");
    assert_eq!(codes(p), [code::INVALID_PATH], "{:?}", p.errors);
    assert_eq!(codes(report(&outcome, "zz-linked")), [code::INVALID_PATH]);
    assert_eq!(report(&outcome, "real").state, PackState::Active);
}
