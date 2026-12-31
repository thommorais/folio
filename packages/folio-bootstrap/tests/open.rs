use std::process::Command;

#[test]
fn opens_a_workspace_as_the_git_user() {
    let folder = tempfile::tempdir().unwrap();
    for args in [
        vec!["init", "--quiet"],
        vec!["config", "user.email", "ann@example.com"],
    ] {
        let status = Command::new("git")
            .arg("-C")
            .arg(folder.path())
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    }

    let folio = folio_bootstrap::open(folder.path().to_path_buf(), "cli");
    folio.init_workspace("acme").unwrap();
    let project = folio.create_project("Demo", "").unwrap();

    assert_eq!(folio.actor(), "ann@example.com");
    assert_eq!(project.audit.updated_by, "ann@example.com");
    let reopened = folio_bootstrap::open(folder.path().to_path_buf(), "desktop");
    assert_eq!(reopened.list_projects().unwrap()[0].id, project.id);
}
