use super::*;
use std::os::unix::fs::{symlink, PermissionsExt};

fn fixture() -> tempfile::TempDir {
    let work = tempfile::tempdir().unwrap();
    for host in ["wps-docs", "wps-slides", "wps-probe"] {
        let dir = work.path().join("Resources").join(host);
        fs::create_dir_all(&dir).unwrap();
        for file in ["main.js", "ribbon.xml", "index.html"] {
            fs::write(dir.join(file), host).unwrap();
        }
    }
    work
}

fn run(home: &Path, action: Action) -> io::Result<usize> {
    configure_in(home, &home.join("Resources"), &home.join("data"), action)
}

#[test]
fn late_install_repairs_credentials_and_preserves_foreign_entries() {
    let work = fixture();
    let home = work.path();
    assert_eq!(run(home, Action::Startup).unwrap(), 0);
    assert!(!home.join("Library").exists());
    let base = home.join(PROFILES[0]).join("jsaddons");
    fs::create_dir_all(&base).unwrap();
    fs::create_dir_all(home.join(PROFILES[1])).unwrap();
    let foreign = r#"<jsplugin name="Other" type="wps" url="A&amp;B/"/>"#;
    fs::write(
        base.join("publish.xml"),
        format!("<jsplugins><!--keep-->{foreign}</jsplugins>"),
    )
    .unwrap();
    fs::write(
        base.join("authaddin.json"),
        r#"{"wps":{"namelist":["Other"],"Other":{"enable":false}},"et":{"unrelated":true}}"#,
    )
    .unwrap();
    assert_eq!(run(home, Action::Startup).unwrap(), 2);
    assert_eq!(run(home, Action::Startup).unwrap(), 0);
    let token = "rotated-0123456789abcdef";
    fs::write(home.join("data/bridge.token"), token).unwrap();
    fs::write(home.join("Resources/wps-docs/main.js"), "new version").unwrap();
    run(home, Action::Repair).unwrap();
    let xml = fs::read_to_string(base.join("publish.xml")).unwrap();
    assert_eq!(xml.matches("<jsplugin ").count(), 3);
    assert!(xml.contains(foreign));
    for item in MAIN {
        let path = base.join(format!("{}_1.0.0", item.name));
        assert!(!path.is_symlink());
        let script = path.join("bridge-token.js");
        assert!(fs::read_to_string(&script).unwrap().contains(token));
        assert_eq!(script.metadata().unwrap().permissions().mode() & 0o077, 0);
    }
    assert_eq!(
        fs::read_to_string(base.join("EqnTide_1.0.0/main.js")).unwrap(),
        "new version"
    );
    run(home, Action::Probe).unwrap();
    assert!(base.join("EqnTideTest_1.0.0/main.js").is_file());
    assert!(!base.join("EqnTideTest_1.0.0/bridge-token.js").exists());
    run(home, Action::RemoveProbe).unwrap();
    assert!(base.join("EqnTide_1.0.0/main.js").is_file());
    assert!(!base.join("EqnTideTest_1.0.0").exists());
    run(home, Action::Remove).unwrap();
    assert!(!base.join("EqnTideSlides_1.0.0").exists());
    let auth: serde_json::Value =
        serde_json::from_slice(&fs::read(base.join("authaddin.json")).unwrap()).unwrap();
    assert_eq!(auth["wps"]["namelist"], serde_json::json!(["Other"]));
    assert_eq!(auth["wps"]["Other"]["enable"], false);
    assert_eq!(auth["et"]["unrelated"], true);
    assert_eq!(
        fs::read_to_string(base.join("publish.xml")).unwrap(),
        format!("<jsplugins><!--keep-->{foreign}</jsplugins>")
    );
}

#[test]
fn malformed_or_locked_profiles_are_left_alone() {
    let work = fixture();
    let home = work.path();
    let base = home.join(PROFILES[1]).join("jsaddons");
    fs::create_dir_all(&base).unwrap();
    for (xml, json) in [
        ("<broken>", "{}"),
        ("<jsplugins/>", "[bad"),
        ("<jsplugins/>", r#"{"wps":false}"#),
    ] {
        fs::write(base.join("publish.xml"), xml).unwrap();
        fs::write(base.join("authaddin.json"), json).unwrap();
        assert!(run(home, Action::Startup).is_err());
        assert_eq!(fs::read_to_string(base.join("publish.xml")).unwrap(), xml);
        assert_eq!(
            fs::read_to_string(base.join("authaddin.json")).unwrap(),
            json
        );
        assert!(!base.join("EqnTide_1.0.0").exists());
    }
    fs::write(base.join("authaddin.json"), "{}").unwrap();
    let lock = fs::File::open(&base).unwrap();
    lock.try_lock().unwrap();
    assert!(run(home, Action::Repair).is_err());
    drop(lock);
    if eqntide::config::effective_uid() != 0 {
        fs::set_permissions(&base, fs::Permissions::from_mode(0o500)).unwrap();
        let result = run(home, Action::Repair);
        fs::set_permissions(&base, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(result.is_err());
    }
    assert!(!base.join("EqnTide_1.0.0").exists());
}

#[test]
fn migrate_fork_symlink_and_refuse_unknown_destination() {
    let work = fixture();
    let home = work.path();
    let base = home.join(PROFILES[0]).join("jsaddons");
    fs::create_dir_all(base.join("EqnTide")).unwrap();
    let link = base.join("EqnTide_1.0.0");
    symlink("unrelated", &link).unwrap();
    assert!(run(home, Action::Repair).is_err());
    assert_eq!(link.read_link().unwrap(), Path::new("unrelated"));
    fs::remove_file(&link).unwrap();
    symlink("EqnTide", &link).unwrap();
    run(home, Action::Repair).unwrap();
    assert!(!link.is_symlink());
    assert!(link.join("main.js").exists());
    assert!(base.join("EqnTide").is_dir());
}

#[test]
fn startup_respects_disabled_registration_until_explicit_repair() {
    let work = fixture();
    let home = work.path();
    let path = home.join(PROFILES[0]).join("jsaddons/authaddin.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        r#"{"wps":{"EqnTide":{"enable":false},"namelist":"EqnTide"}}"#,
    )
    .unwrap();
    for (action, expected) in [(Action::Startup, false), (Action::Repair, true)] {
        run(home, action).unwrap();
        let auth: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(auth["wps"]["EqnTide"]["enable"], expected);
    }
}
