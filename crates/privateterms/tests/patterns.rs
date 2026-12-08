//! Version-3 declarations through the public file, model and matcher boundaries.
use privateterms::{
    parse, read_file_level, resolve, to_toml, to_yaml, Action, DeclarationErrorKind, Format,
    LevelKind, Matcher, Member, TermMode,
};

#[test]
fn external_files_join_repository_levels_and_round_trip() {
    let root = tempfile::tempdir().unwrap();
    let repository = root.path().join("repository");
    let domain = root.path().join("domain");
    std::fs::create_dir(&repository).unwrap();
    std::fs::create_dir(&domain).unwrap();
    std::fs::write(
        repository.join("private-terms.toml"),
        "schema_version = 1\nterms = ['quillmoss']\n",
    )
    .unwrap();
    let own = privateterms::read_dir_level(&repository, LevelKind::Repository)
        .unwrap()
        .unwrap();
    let yaml = b"schema_version: 3\npatterns: ['ID-\\d+']\npublic_patterns: ['quillmoss ID-0']\n";
    let declaration = parse(yaml, Format::Yaml, LevelKind::Fallback).unwrap();
    for (name, content, format) in [
        ("shared.toml", to_toml(&declaration), Format::Toml),
        ("shared.yaml", to_yaml(&declaration), Format::Yaml),
        ("shared.yml", to_yaml(&declaration), Format::Yaml),
    ] {
        assert_eq!(
            parse(content.as_bytes(), format, LevelKind::Fallback).unwrap(),
            declaration
        );
        let path = domain.join(name);
        std::fs::write(&path, content).unwrap();
        let external = read_file_level(&path, LevelKind::Fallback)
            .unwrap()
            .unwrap();
        assert_eq!(external.dir, domain);
        let rules = resolve(vec![], &[own.clone(), external], &[]).unwrap();
        let matcher = Matcher::new(rules, &[]).unwrap();
        let hits = matcher.hits("quillmoss ID-0 ID-1");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].span, 15..19);
        assert_eq!(matcher.rules()[hits[0].rule].rule.term, "ID-\\d+");
        assert_eq!(matcher.rules()[hits[0].rule].action, Action::Reject);
        assert_eq!(matcher.rules()[hits[0].rule].rule.mode, TermMode::Pattern);
        assert_eq!(matcher.exempted("quillmoss ID-0"), 2);
        assert_eq!(matcher.replace("ID-1").remaining, vec![1]);
        assert!(matcher.find("quillmoss").contains(&0));
    }
    assert!(
        read_file_level(&domain.join("absent.toml"), LevelKind::Fallback)
            .unwrap()
            .is_none()
    );
}

#[test]
fn file_errors_preserve_location_without_disclosing_contents() {
    let root = tempfile::tempdir().unwrap();
    for (name, content, kind) in [
        (
            "invalid.yaml",
            "schema_version: 3\npatterns: ['(?=secret)']",
            DeclarationErrorKind::InvalidPattern,
        ),
        (
            "empty.toml",
            "schema_version = 3\npublic_patterns = ['a*']",
            DeclarationErrorKind::PatternMatchesEmpty,
        ),
        (
            "old.yaml",
            "schema_version: 2\npatterns: []",
            DeclarationErrorKind::MemberRequiresVersion3,
        ),
        (
            "broken.toml",
            "schema_version = [",
            DeclarationErrorKind::Malformed,
        ),
        (
            "unknown.txt",
            "schema_version: 3",
            DeclarationErrorKind::Unreadable,
        ),
    ] {
        let path = root.path().join(name);
        std::fs::write(&path, content).unwrap();
        let error = read_file_level(&path, LevelKind::Directory).unwrap_err();
        assert_eq!(error.kind, kind);
        assert_eq!(error.path.as_ref(), Some(&path));
        assert!(!format!("{error:?} {error}").contains("secret"));
    }
    assert_eq!(
        read_file_level(root.path(), LevelKind::Fallback)
            .unwrap_err()
            .kind,
        DeclarationErrorKind::Unreadable
    );
    for member in ["patterns", "public_patterns"] {
        for value in ["[42]", "'x'", "['valid', '(?=secret)']", "['valid', '']"] {
            let text = format!("schema_version = 3\n{member} = {value}");
            let error = parse(text.as_bytes(), Format::Toml, LevelKind::Repository).unwrap_err();
            assert_eq!(
                error.member,
                Some(if member == "patterns" {
                    Member::Patterns
                } else {
                    Member::PublicPatterns
                })
            );
            if value.starts_with("['valid'") {
                assert_eq!(error.entry, Some(2));
            }
        }
    }
}

#[test]
fn public_patterns_cover_unicode_terms_and_patterns_without_phrase_boundaries() {
    let declaration = parse(
        "schema_version = 3\nterms = ['İ', 'quillmoss']\npatterns = ['ID-\\d+']\npublic_patterns = ['İ', 'quillmossID-0']".as_bytes(),
        Format::Toml, LevelKind::Repository,
    ).unwrap();
    let rules = resolve(
        vec![],
        &[privateterms::Level {
            kind: LevelKind::Repository,
            dir: Default::default(),
            declaration,
        }],
        &[],
    )
    .unwrap();
    let matcher = Matcher::new(rules, &[]).unwrap();
    assert!(matcher.hits("İ quillmossID-0").is_empty());
    assert_eq!(matcher.exempted("İ quillmossID-0"), 2);
    let hits = matcher.hits("İ ID-1");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].span, 3..7);
}

#[test]
fn version_three_schema_and_empty_serialization_are_compatible() {
    let declaration = parse(b"schema_version = 3", Format::Toml, LevelKind::Repository).unwrap();
    assert_eq!(
        serde_json::to_value(&declaration).unwrap(),
        serde_json::json!({"schema_version": 3})
    );
    let schema = serde_json::to_value(schemars::schema_for!(privateterms::Declaration)).unwrap();
    for member in ["patterns", "public_patterns"] {
        assert_eq!(schema["properties"][member]["type"], "array");
        assert_eq!(schema["properties"][member]["items"]["type"], "string");
    }
}

#[test]
fn pattern_modes_are_named_in_schema_and_wire_rules() {
    let modes = [
        (TermMode::Pattern, "pattern"),
        (TermMode::PublicPattern, "public-pattern"),
    ];
    let schema = serde_json::to_value(schemars::schema_for!(TermMode)).unwrap();
    let variants = schema["oneOf"].as_array().unwrap();
    for (mode, name) in modes {
        assert!(variants.iter().any(|variant| variant["const"] == name));
        let rule = privateterms::ResolvedRule {
            rule: privateterms::TermRule {
                term: "ID-\\d+".into(),
                mode,
                case_sensitive: true,
            },
            action: Action::Reject,
            origin: "fallback".into(),
        };
        let wire = serde_json::to_value(&rule).unwrap();
        assert_eq!(
            wire,
            serde_json::json!({
                "rule": { "term": "ID-\\d+", "mode": name, "case_sensitive": true },
                "action": "reject", "origin": "fallback"
            })
        );
        assert_eq!(
            serde_json::from_value::<privateterms::ResolvedRule>(wire).unwrap(),
            rule
        );
    }
}

#[test]
fn direct_matcher_rules_validate_patterns_without_disclosing_them() {
    for mode in [TermMode::Pattern, TermMode::PublicPattern] {
        for pattern in ["(?=quillmoss)", "quillmoss|"] {
            let rule = privateterms::ResolvedRule {
                rule: privateterms::TermRule {
                    term: pattern.into(),
                    mode,
                    case_sensitive: true,
                },
                action: Action::Reject,
                origin: "caller".into(),
            };
            let error = match Matcher::new(vec![rule], &[]) {
                Ok(_) => panic!("invalid pattern accepted"),
                Err(error) => error,
            };
            assert!(!format!("{error} {error:?}").contains("quillmoss"));
        }
    }
}
