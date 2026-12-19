//! End-to-end resolver tests against a local registry stub (no network).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use base64::Engine;
use dshr_npm::{InstallOptions, Installer, PackageSpec};

/// Minimal HTTP server: exact-path routes served from a shared map.
struct Stub {
    base: String,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Stub {
    /// Binds first (so tarball URLs can carry the real address), installs the
    /// routes, and only then starts accepting — an early request can never see
    /// an empty table.
    fn start(routes: HashMap<String, Vec<u8>>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        let base = format!("http://{}", listener.local_addr().expect("addr"));
        let patched: HashMap<String, Vec<u8>> = routes
            .into_iter()
            .map(|(path, body)| {
                let body = match String::from_utf8(body) {
                    Ok(text) => text.replace("REPLACED", &base).into_bytes(),
                    Err(error) => error.into_bytes(),
                };
                (path, body)
            })
            .collect();
        let routes = Arc::new(std::sync::Mutex::new(patched));
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let shared = Arc::clone(&routes);
        let handle = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    // One thread per connection: a slow client must not wedge
                    // the accept loop (tests run in parallel).
                    Ok((stream, _)) => {
                        let routes = Arc::clone(&shared);
                        std::thread::spawn(move || respond(stream, &routes));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            base,
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn respond(mut stream: TcpStream, routes: &std::sync::Mutex<HashMap<String, Vec<u8>>>) {
    // macOS accepts sockets on a non-blocking listener as non-blocking, so an
    // immediate read can return WouldBlock before the request arrives — that
    // looked like an empty request line and answered 404. Block explicitly.
    let _ = stream.set_nonblocking(false);
    // Read the whole request head: under parallel test load a single `read`
    // can return a partial request line, which used to break the route lookup.
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                buffer.extend_from_slice(&chunk[..read]);
                if buffer.windows(4).any(|window| window == b"\r\n\r\n") || buffer.len() > 64 * 1024
                {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let request = String::from_utf8_lossy(&buffer);
    let request_line = request.lines().next().unwrap_or("").to_owned();
    let path = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_owned();
    let path = path.as_str();
    let body = routes.lock().expect("routes").get(path).cloned();
    let (status, body) = match body {
        Some(body) => ("200 OK", body),
        None => {
            eprintln!("[stub] 404 for path {path:?} (request line {request_line:?})");
            ("404 Not Found", b"{\"error\":\"not found\"}".to_vec())
        }
    };
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(&body);
}

fn sri(bytes: &[u8]) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA512, bytes);
    format!(
        "sha512-{}",
        base64::engine::general_purpose::STANDARD.encode(digest.as_ref())
    )
}

/// Builds a `.tar.gz` npm tarball with `package/package.json` and optional files.
fn append_file<W: Write>(builder: &mut tar::Builder<W>, path: &str, body: &[u8]) {
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o644);
    header.set_size(body.len() as u64);
    header.set_cksum();
    builder
        .append_data(&mut header, path, body)
        .expect("append");
}

fn tarball(package_json: &str, files: &[(&str, &str)]) -> Vec<u8> {
    let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    let mut builder = tar::Builder::new(encoder);
    append_file(
        &mut builder,
        "package/package.json",
        package_json.as_bytes(),
    );
    for (path, body) in files {
        append_file(&mut builder, &format!("package/{path}"), body.as_bytes());
    }
    builder.into_inner().expect("tar").finish().expect("gzip")
}

struct Package {
    name: &'static str,
    version: &'static str,
    dependencies: &'static [(&'static str, &'static str)],
}

/// Builds one packument (all versions of `name`) plus its tarball routes.
fn build_packument(name: &str, versions: &[VersionSpec<'_>]) -> (Vec<u8>, Vec<(String, Vec<u8>)>) {
    build_packument_with_peers(name, versions, &[], &[])
}

/// Same, with `peerDependencies` and optional peers for every version.
fn build_packument_with_peers(
    name: &str,
    versions: &[VersionSpec<'_>],
    peers: &[(&str, &str)],
    optional_peers: &[&str],
) -> (Vec<u8>, Vec<(String, Vec<u8>)>) {
    let mut tarballs = Vec::new();
    let mut encoded_versions = serde_json::Map::new();
    let mut latest: Option<semver::Version> = None;
    for (version, dependencies) in versions {
        let tarball_path = format!("/tarballs/{name}-{version}.tgz");
        let body = tarball(
            &format!("{{\"name\":\"{name}\",\"version\":\"{version}\"}}"),
            &[("index.js", "module.exports = 1;\n")],
        );
        let integrity = sri(&body);
        tarballs.push((tarball_path.clone(), body));
        let dependencies: serde_json::Map<String, serde_json::Value> = dependencies
            .iter()
            .map(|(dep, requirement)| {
                (
                    (*dep).to_owned(),
                    serde_json::Value::String((*requirement).to_owned()),
                )
            })
            .collect();
        encoded_versions.insert(
            (*version).to_owned(),
            serde_json::json!({
                "version": version,
                "dependencies": dependencies,
                "peerDependencies": peers
                    .iter()
                    .map(|(dep, requirement)| {
                        ((*dep).to_owned(), serde_json::Value::String((*requirement).to_owned()))
                    })
                    .collect::<serde_json::Map<_, _>>(),
                "peerDependenciesMeta": optional_peers
                    .iter()
                    .map(|name| ((*name).to_owned(), serde_json::json!({"optional": true})))
                    .collect::<serde_json::Map<_, _>>(),
                "dist": { "tarball": format!("REPLACED{tarball_path}"), "integrity": integrity },
            }),
        );
        let parsed = semver::Version::parse(version).expect("version");
        if latest.as_ref().is_none_or(|current| parsed > *current) {
            latest = Some(parsed);
        }
    }
    let latest = latest.expect("at least one version").to_string();
    let packument = serde_json::json!({
        "name": name,
        "dist-tags": { "latest": latest },
        "versions": encoded_versions,
    });
    (serde_json::to_vec(&packument).expect("packument"), tarballs)
}

/// One published version: version string plus its dependency list.
type VersionSpec<'a> = (&'a str, &'a [(&'a str, &'a str)]);

/// Versions grouped by package name.
type GroupedVersions = std::collections::BTreeMap<&'static str, Vec<VersionSpec<'static>>>;

/// Registers every package, grouping versions by name.
fn registry(routes: &mut HashMap<String, Vec<u8>>, packages: &[Package]) {
    let mut grouped: GroupedVersions = std::collections::BTreeMap::new();
    for package in packages {
        grouped
            .entry(package.name)
            .or_default()
            .push((package.version, package.dependencies));
    }
    for (name, versions) in grouped {
        let (body, tarballs) = build_packument(name, &versions);
        for (path, tarball) in tarballs {
            routes.insert(path, tarball);
        }
        routes.insert(format!("/{name}"), body);
    }
}

#[tokio::test]
async fn installs_npm_aliases_under_their_dependency_name() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[
            Package {
                name: "host",
                version: "1.0.0",
                dependencies: &[("aliased", "npm:real@^1.0.0")],
            },
            Package {
                name: "real",
                version: "1.2.0",
                dependencies: &[],
            },
        ],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let installer = Installer::with_registry(&stub.base, home.path());

    let report = installer
        .install(
            target.path(),
            &[
                PackageSpec::parse("alias@npm:real@^1").expect("alias spec"),
                PackageSpec::parse("host").expect("host spec"),
            ],
            &InstallOptions::default(),
        )
        .await
        .expect("install");

    assert_eq!(report.version_of("alias"), Some("1.2.0"));
    assert_eq!(report.path_of("alias"), Some("node_modules/alias"));
    assert!(target.path().join("node_modules/alias/index.js").is_file());
    assert!(!target.path().join("node_modules/real").exists());
    assert_eq!(report.version_of("aliased"), Some("1.2.0"));
    assert!(
        target
            .path()
            .join("node_modules/aliased/index.js")
            .is_file()
    );
    let installed: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(report.lock_path).expect("lock"))
            .expect("json");
    assert!(
        installed["roots"]
            .as_array()
            .is_some_and(|roots| roots.iter().any(|root| root == "alias@npm:real@^1")),
        "{installed}"
    );
}

#[tokio::test]
async fn installs_workspace_ranges_from_the_registry() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[
            Package {
                name: "host",
                version: "1.0.0",
                dependencies: &[("real", "workspace:^1.0.0")],
            },
            Package {
                name: "real",
                version: "1.2.0",
                dependencies: &[],
            },
        ],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let installer = Installer::with_registry(&stub.base, home.path());

    let report = installer
        .install(
            target.path(),
            &[PackageSpec::parse("host").expect("host spec")],
            &InstallOptions::default(),
        )
        .await
        .expect("install");

    assert_eq!(report.version_of("real"), Some("1.2.0"));
    assert!(target.path().join("node_modules/real/index.js").is_file());
}

/// Starts a stub serving `routes` (tarball URLs are patched to the live
/// address).
fn start(routes: HashMap<String, Vec<u8>>) -> Stub {
    Stub::start(routes)
}

#[tokio::test]
async fn installs_transitive_dependencies() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[
            Package {
                name: "a",
                version: "1.1.0",
                dependencies: &[("b", "^2.0.0")],
            },
            Package {
                name: "b",
                version: "2.3.0",
                dependencies: &[],
            },
        ],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let installer = Installer::with_registry(&stub.base, home.path());

    let report = installer
        .install(
            target.path(),
            &[PackageSpec::parse("a@^1").expect("spec")],
            &InstallOptions::default(),
        )
        .await
        .expect("install");

    assert_eq!(report.version_of("a"), Some("1.1.0"));
    assert_eq!(report.version_of("b"), Some("2.3.0"));
    assert_eq!(report.path_of("b"), Some("node_modules/b"));
    assert!(target.path().join("node_modules/a/index.js").is_file());
    assert!(target.path().join("node_modules/b/index.js").is_file());
    let lock = std::fs::read_to_string(&report.lock_path).expect("lock");
    assert!(lock.contains("a@1.1.0"), "{lock}");
    assert!(lock.contains("b@2.3.0"), "{lock}");
    assert!(lock.contains("\"roots\""), "{lock}");
}

#[tokio::test]
async fn nests_conflicting_versions() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[
            Package {
                name: "a",
                version: "1.0.0",
                dependencies: &[("b", "^1.0.0")],
            },
            Package {
                name: "c",
                version: "1.0.0",
                dependencies: &[("b", "^2.0.0")],
            },
            Package {
                name: "b",
                version: "1.5.0",
                dependencies: &[],
            },
            Package {
                name: "b",
                version: "2.5.0",
                dependencies: &[],
            },
        ],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let installer = Installer::with_registry(&stub.base, home.path());

    let report = installer
        .install(
            target.path(),
            &[
                PackageSpec::parse("a").expect("a"),
                PackageSpec::parse("c").expect("c"),
            ],
            &InstallOptions::default(),
        )
        .await
        .expect("install");

    assert_eq!(
        report.version_of("b"),
        Some("1.5.0"),
        "first version hoists"
    );
    assert!(
        target
            .path()
            .join("node_modules/c/node_modules/b/package.json")
            .is_file(),
        "conflicting version nests under its dependent"
    );
    let nested = std::fs::read_to_string(
        target
            .path()
            .join("node_modules/c/node_modules/b/package.json"),
    )
    .expect("nested package.json");
    assert!(nested.contains("2.5.0"), "{nested}");
}

#[tokio::test]
async fn reuses_one_hoisted_copy_for_compatible_dependents() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[
            Package {
                name: "a",
                version: "1.0.0",
                dependencies: &[("b", "^2.0.0")],
            },
            Package {
                name: "c",
                version: "1.0.0",
                dependencies: &[("b", "^2.0.0")],
            },
            Package {
                name: "b",
                version: "2.1.0",
                dependencies: &[],
            },
        ],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let installer = Installer::with_registry(&stub.base, home.path());

    let report = installer
        .install(
            target.path(),
            &[
                PackageSpec::parse("a").expect("a"),
                PackageSpec::parse("c").expect("c"),
            ],
            &InstallOptions::default(),
        )
        .await
        .expect("install");

    assert_eq!(report.packages.len(), 3, "b is installed once");
    assert!(!target.path().join("node_modules/c/node_modules").exists());
    let cas = std::fs::read_dir(home.path().join("npm/cas"))
        .expect("cas")
        .count();
    assert_eq!(cas, 3, "one content-addressed copy per package version");
}

#[tokio::test]
async fn rejects_a_tarball_with_a_wrong_integrity() {
    let (body, tarballs) = build_packument("a", &[("1.0.0", &[])]);
    let mut packument: serde_json::Value = serde_json::from_slice(&body).expect("json");
    packument["versions"]["1.0.0"]["dist"]["integrity"] = serde_json::json!("sha512-AAAA");
    let mut routes = HashMap::new();
    for (path, tarball) in tarballs {
        routes.insert(path, tarball);
    }
    routes.insert(
        "/a".to_owned(),
        serde_json::to_vec(&packument).expect("json"),
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let installer = Installer::with_registry(&stub.base, home.path());

    let error = installer
        .install(
            target.path(),
            &[PackageSpec::parse("a").expect("spec")],
            &InstallOptions::default(),
        )
        .await
        .expect_err("must fail");
    assert!(
        error.to_string().contains("integrity check failed"),
        "unexpected error: {error}"
    );
    assert!(!target.path().join("node_modules").exists());
    let cas = home.path().join("npm/cas");
    assert!(!cas.exists() || std::fs::read_dir(&cas).expect("cas").count() == 0);
}

#[tokio::test]
async fn installs_peer_dependencies_and_skips_optional_peers() {
    let (host_body, host_tarballs) = build_packument_with_peers(
        "host",
        &[("1.0.0", &[])],
        &[("@scope/core", "^1.0.0"), ("@scope/optional-peer", "^9")],
        &["@scope/optional-peer"],
    );
    let (core_body, core_tarballs) = build_packument("@scope/core", &[("1.2.0", &[])]);
    let mut routes = HashMap::new();
    for (path, body) in host_tarballs.into_iter().chain(core_tarballs) {
        routes.insert(path, body);
    }
    routes.insert("/host".to_owned(), host_body);
    routes.insert("/@scope%2Fcore".to_owned(), core_body);
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let installer = Installer::with_registry(&stub.base, home.path());

    let report = installer
        .install(
            target.path(),
            &[PackageSpec::parse("host").expect("spec")],
            &InstallOptions::default(),
        )
        .await
        .expect("peers must not fail the install");

    assert_eq!(report.version_of("host"), Some("1.0.0"));
    assert_eq!(report.version_of("@scope/core"), Some("1.2.0"));
    assert_eq!(
        report.path_of("@scope/core"),
        Some("node_modules/@scope/core")
    );
    assert!(
        target
            .path()
            .join("node_modules/@scope/core/package.json")
            .is_file()
    );
    assert!(
        report.version_of("@scope/optional-peer").is_none(),
        "an unresolvable optional peer is skipped"
    );
}

#[tokio::test]
async fn offline_install_reuses_cached_metadata_and_store() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[Package {
            name: "a",
            version: "1.0.0",
            dependencies: &[],
        }],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let spec = [PackageSpec::parse("a").expect("spec")];
    Installer::with_registry(&stub.base, home.path())
        .install(target.path(), &spec, &InstallOptions::default())
        .await
        .expect("online install");
    std::fs::remove_dir_all(target.path().join("node_modules")).expect("clean");

    let offline = Installer::with_registry(&stub.base, home.path()).offline();
    let report = offline
        .install(target.path(), &spec, &InstallOptions::default())
        .await
        .expect("offline install");
    assert_eq!(report.version_of("a"), Some("1.0.0"));
    assert!(target.path().join("node_modules/a/index.js").is_file());
}

// ---------------------------------------------------------------------------
// Local, workspace and git sources (t8)
// ---------------------------------------------------------------------------

use std::path::Path;

fn write_local_package(
    dir: &Path,
    name: &str,
    version: &str,
    dependencies: &[(&str, &str)],
    files: &[(&str, &str)],
) {
    std::fs::create_dir_all(dir).expect("package dir");
    let dependencies: serde_json::Map<String, serde_json::Value> = dependencies
        .iter()
        .map(|(dep, requirement)| {
            (
                (*dep).to_owned(),
                serde_json::Value::String((*requirement).to_owned()),
            )
        })
        .collect();
    std::fs::write(
        dir.join("package.json"),
        serde_json::json!({
            "name": name,
            "version": version,
            "dependencies": dependencies,
        })
        .to_string(),
    )
    .expect("manifest");
    for (path, body) in files {
        let file = dir.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).expect("file dir");
        }
        std::fs::write(file, body).expect("file");
    }
}

fn git_available() -> bool {
    std::process::Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

/// Absolute file URL for a local git repository (`file:///C:/...` on Windows,
/// `file:///path` on Unix).
fn git_file_url(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    if raw.starts_with('/') {
        format!("file://{raw}")
    } else {
        format!("file:///{raw}")
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "user.name=dshr-test",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// Creates a committed git repository; returns `(repo dir, HEAD commit)`.
fn create_git_package(
    root: &Path,
    dir_name: &str,
    name: &str,
    version: &str,
    dependencies: &[(&str, &str)],
) -> (std::path::PathBuf, String) {
    let dir = root.join(dir_name);
    write_local_package(
        &dir,
        name,
        version,
        dependencies,
        &[("index.js", "module.exports = 1;\n")],
    );
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "init"]);
    let commit = git(&dir, &["rev-parse", "HEAD"]);
    assert_eq!(commit.len(), 40, "commit: {commit}");
    (dir, commit)
}

#[tokio::test]
async fn installs_a_local_directory_with_its_registry_dependencies() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[Package {
            name: "dep",
            version: "1.0.0",
            dependencies: &[],
        }],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let work = tempfile::tempdir().expect("work");
    let source = work.path().join("local-plugin");
    write_local_package(
        &source,
        "local-pkg",
        "1.0.0",
        &[("dep", "^1.0.0")],
        &[("index.js", "module.exports = 'local';\n")],
    );
    let spec = PackageSpec::parse(&format!("file:{}", source.display())).expect("spec");
    let installer = Installer::with_registry(&stub.base, home.path());
    let report = installer
        .install(target.path(), &[spec], &InstallOptions::default())
        .await
        .expect("install");
    assert_eq!(report.version_of("local-pkg"), Some("1.0.0"));
    assert_eq!(report.version_of("dep"), Some("1.0.0"));
    assert!(
        target
            .path()
            .join("node_modules/local-pkg/index.js")
            .is_file()
    );
    assert!(target.path().join("node_modules/dep/index.js").is_file());
    let root = report.first_root().expect("root");
    assert_eq!(root.name, "local-pkg");
    assert!(root.spec.starts_with("file:"), "{}", root.spec);
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert_eq!(
        lock["packages"]["local-pkg@1.0.0"]["source"]["kind"],
        "local"
    );
    assert_eq!(
        lock["packages"]["local-pkg@1.0.0"]["resolved"]
            .as_str()
            .map(|value| value.starts_with("file:")),
        Some(true)
    );
}

#[tokio::test]
async fn link_specs_install_the_same_package() {
    let mut routes = HashMap::new();
    registry(&mut routes, &[]);
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let work = tempfile::tempdir().expect("work");
    let source = work.path().join("linked");
    write_local_package(
        &source,
        "linked-pkg",
        "1.0.0",
        &[],
        &[("index.js", "module.exports = 1;\n")],
    );
    let spec = PackageSpec::parse(&format!("link:{}", source.display())).expect("spec");
    let installer = Installer::with_registry(&stub.base, home.path());
    let report = installer
        .install(target.path(), &[spec], &InstallOptions::default())
        .await
        .expect("install");
    assert_eq!(report.version_of("linked-pkg"), Some("1.0.0"));
    assert!(
        target
            .path()
            .join("node_modules/linked-pkg/index.js")
            .is_file()
    );
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert_eq!(
        lock["packages"]["linked-pkg@1.0.0"]["source"]["kind"],
        "local"
    );
    assert_eq!(lock["packages"]["linked-pkg@1.0.0"]["source"]["link"], true);
}

#[tokio::test]
async fn installs_a_local_tarball_from_the_store() {
    let mut routes = HashMap::new();
    registry(&mut routes, &[]);
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let work = tempfile::tempdir().expect("work");
    let body = tarball(
        r#"{"name":"tarball-pkg","version":"1.5.0"}"#,
        &[("index.js", "module.exports = 2;\n")],
    );
    let archive = work.path().join("tarball-pkg.tgz");
    std::fs::write(&archive, body).expect("tarball");
    let spec = PackageSpec::parse(&format!("file:{}", archive.display())).expect("spec");
    let installer = Installer::with_registry(&stub.base, home.path());
    let report = installer
        .install(
            target.path(),
            std::slice::from_ref(&spec),
            &InstallOptions::default(),
        )
        .await
        .expect("install");
    assert_eq!(report.version_of("tarball-pkg"), Some("1.5.0"));
    assert!(
        target
            .path()
            .join("node_modules/tarball-pkg/index.js")
            .is_file()
    );
    let root = report.first_root().expect("root");
    assert!(root.spec.starts_with("file:"), "{}", root.spec);
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert_eq!(
        lock["packages"]["tarball-pkg@1.5.0"]["source"]["kind"],
        "local"
    );
    assert_eq!(
        lock["packages"]["tarball-pkg@1.5.0"]["source"]["tarball"],
        true
    );
    let cas = std::fs::read_dir(home.path().join("npm/cas"))
        .expect("cas")
        .count();
    assert_eq!(cas, 1, "local tarball is content-addressed");

    std::fs::remove_dir_all(target.path().join("node_modules")).expect("clean");
    let offline = Installer::with_registry(&stub.base, home.path()).offline();
    let report = offline
        .install(target.path(), &[spec], &InstallOptions::default())
        .await
        .expect("offline install from lock/local tarball");
    assert_eq!(report.version_of("tarball-pkg"), Some("1.5.0"));
}

#[tokio::test]
async fn resolves_relative_file_dependencies_of_a_local_package() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[Package {
            name: "dep",
            version: "1.0.0",
            dependencies: &[],
        }],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let work = tempfile::tempdir().expect("work");
    let packages = work.path().join("packages");
    let a = packages.join("a");
    write_local_package(
        &a,
        "a-pkg",
        "1.0.0",
        &[("b", "file:../b")],
        &[("index.js", "module.exports = 'a';\n")],
    );
    let b = packages.join("b");
    write_local_package(
        &b,
        "b-pkg",
        "2.0.0",
        &[("dep", "^1.0.0")],
        &[("index.js", "module.exports = 'b';\n")],
    );
    let spec = PackageSpec::parse(&format!("file:{}", a.display())).expect("spec");
    let installer = Installer::with_registry(&stub.base, home.path());
    let report = installer
        .install(target.path(), &[spec], &InstallOptions::default())
        .await
        .expect("install");
    assert_eq!(report.version_of("a-pkg"), Some("1.0.0"));
    assert_eq!(report.version_of("b"), Some("2.0.0"));
    assert_eq!(report.path_of("b"), Some("node_modules/b"));
    assert!(target.path().join("node_modules/b/index.js").is_file());
    assert!(target.path().join("node_modules/dep/index.js").is_file());
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert_eq!(lock["packages"]["b@2.0.0"]["source"]["kind"], "local");
}

#[tokio::test]
async fn resolves_the_workspace_protocol_inside_a_local_monorepo() {
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[Package {
            name: "dep",
            version: "1.0.0",
            dependencies: &[],
        }],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let work = tempfile::tempdir().expect("work");
    std::fs::write(
        work.path().join("pnpm-workspace.yaml"),
        "packages:\n  - 'packages/*'\n",
    )
    .expect("workspace");
    let app = work.path().join("packages/app");
    write_local_package(
        &app,
        "app",
        "1.0.0",
        &[
            ("@scope/lib", "workspace:*"),
            ("tools", "workspace:^2.0.0"),
            ("dep", "^1.0.0"),
        ],
        &[("index.js", "module.exports = 'app';\n")],
    );
    let lib = work.path().join("packages/lib");
    write_local_package(
        &lib,
        "@scope/lib",
        "3.0.0",
        &[],
        &[("index.js", "module.exports = 'lib';\n")],
    );
    let tools = work.path().join("packages/tools");
    write_local_package(
        &tools,
        "tools",
        "2.1.0",
        &[],
        &[("index.js", "module.exports = 'tools';\n")],
    );
    let spec = PackageSpec::parse(&format!("file:{}", app.display())).expect("spec");
    let installer = Installer::with_registry(&stub.base, home.path());
    let report = installer
        .install(target.path(), &[spec], &InstallOptions::default())
        .await
        .expect("install");
    assert_eq!(report.version_of("@scope/lib"), Some("3.0.0"));
    assert_eq!(report.version_of("tools"), Some("2.1.0"));
    assert_eq!(report.version_of("dep"), Some("1.0.0"));
    assert!(
        target
            .path()
            .join("node_modules/@scope/lib/index.js")
            .is_file()
    );
    assert!(target.path().join("node_modules/tools/index.js").is_file());
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert_eq!(
        lock["packages"]["@scope/lib@3.0.0"]["source"]["kind"],
        "local"
    );
}

#[tokio::test]
async fn resolves_transitive_git_dependencies_of_registry_packages() {
    if !git_available() {
        eprintln!("git is not installed; skipping transitive git dependency test");
        return;
    }
    let work = tempfile::tempdir().expect("work");
    let (repo, commit) = create_git_package(
        work.path(),
        "gitdep-repo",
        "gitdep",
        "2.0.0",
        &[("leaf", "^1.0.0")],
    );
    let git_spec = format!("git+{}#main", git_file_url(&repo));
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[Package {
            name: "leaf",
            version: "1.0.0",
            dependencies: &[],
        }],
    );
    let (host_body, host_tarballs) =
        build_packument("host", &[("1.0.0", &[("gitdep", git_spec.as_str())])]);
    for (path, body) in host_tarballs {
        routes.insert(path, body);
    }
    routes.insert("/host".to_owned(), host_body);
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let installer = Installer::with_registry(&stub.base, home.path());
    let report = installer
        .install(
            target.path(),
            &[PackageSpec::parse("host").expect("spec")],
            &InstallOptions::default(),
        )
        .await
        .expect("install");
    assert_eq!(report.version_of("host"), Some("1.0.0"));
    assert_eq!(report.version_of("gitdep"), Some("2.0.0"));
    assert_eq!(report.version_of("leaf"), Some("1.0.0"));
    assert!(
        target
            .path()
            .join("node_modules/gitdep/package.json")
            .is_file()
    );
    assert!(!target.path().join("node_modules/gitdep/.git").exists());
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert_eq!(lock["packages"]["gitdep@2.0.0"]["source"]["kind"], "git");
    assert_eq!(
        lock["packages"]["gitdep@2.0.0"]["source"]["commit"],
        commit.as_str()
    );
    assert!(
        lock["packages"]["gitdep@2.0.0"]["resolved"]
            .as_str()
            .is_some_and(|value| value.starts_with("git+file://") && value.contains(&commit))
    );

    // Offline replay: no registry metadata cache and no network, only the lock,
    // the content-addressed store and the cached git checkout.
    std::fs::remove_dir_all(target.path().join("node_modules")).expect("clean");
    let metadata = home.path().join("npm/registry");
    if metadata.exists() {
        std::fs::remove_dir_all(metadata).expect("clean metadata");
    }
    let offline = Installer::with_registry(&stub.base, home.path()).offline();
    let report = offline
        .install(
            target.path(),
            &[PackageSpec::parse("host").expect("spec")],
            &InstallOptions::default(),
        )
        .await
        .expect("offline replay from lock and cache");
    assert_eq!(report.version_of("gitdep"), Some("2.0.0"));
    assert_eq!(report.version_of("leaf"), Some("1.0.0"));
    assert!(target.path().join("node_modules/gitdep/index.js").is_file());
}

#[tokio::test]
async fn installs_a_top_level_git_spec_and_pins_the_commit() {
    if !git_available() {
        eprintln!("git is not installed; skipping top-level git spec test");
        return;
    }
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[Package {
            name: "dep",
            version: "1.0.0",
            dependencies: &[],
        }],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let work = tempfile::tempdir().expect("work");
    let (repo, commit) = create_git_package(
        work.path(),
        "top-repo",
        "top-git",
        "0.4.0",
        &[("dep", "^1.0.0")],
    );
    let raw = format!("git+{}#main", git_file_url(&repo));
    let installer = Installer::with_registry(&stub.base, home.path());
    let mut spec = PackageSpec::parse(&raw).expect("spec");
    let name = installer
        .resolve_package_name(&mut spec, false)
        .expect("name");
    assert_eq!(name, "top-git");
    assert!(
        spec.display().contains(&commit),
        "the pinned spec names the commit: {}",
        spec.display()
    );
    let report = installer
        .install(target.path(), &[spec.clone()], &InstallOptions::default())
        .await
        .expect("install");
    assert_eq!(report.version_of("top-git"), Some("0.4.0"));
    assert_eq!(report.version_of("dep"), Some("1.0.0"));
    assert!(
        target
            .path()
            .join("node_modules/top-git/index.js")
            .is_file()
    );
    assert_eq!(
        report.first_root().map(|root| root.name.as_str()),
        Some("top-git")
    );
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert!(
        lock["packages"]["top-git@0.4.0"]["resolved"]
            .as_str()
            .is_some_and(|value| value.ends_with(&format!("#{commit}")))
    );

    std::fs::remove_dir_all(target.path().join("node_modules")).expect("clean");
    let offline = Installer::with_registry(&stub.base, home.path()).offline();
    let report = offline
        .install(target.path(), &[spec], &InstallOptions::default())
        .await
        .expect("offline install of a pinned git spec");
    assert_eq!(report.version_of("top-git"), Some("0.4.0"));
}

#[tokio::test]
async fn lock_pins_ranges_while_tags_resolve_fresh() {
    let mut old_routes = HashMap::new();
    registry(
        &mut old_routes,
        &[Package {
            name: "a",
            version: "1.0.0",
            dependencies: &[],
        }],
    );
    let old = start(old_routes);
    let mut new_routes = HashMap::new();
    registry(
        &mut new_routes,
        &[Package {
            name: "a",
            version: "1.1.0",
            dependencies: &[],
        }],
    );
    let new = start(new_routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");

    let range = [PackageSpec::parse("a@^1").expect("spec")];
    Installer::with_registry(&old.base, home.path())
        .install(target.path(), &range, &InstallOptions::default())
        .await
        .expect("first install");
    // A newer registry version exists, but the lock entry satisfies ^1: the
    // version stays pinned without contacting the registry.
    let report = Installer::with_registry(&new.base, home.path())
        .install(target.path(), &range, &InstallOptions::default())
        .await
        .expect("locked install");
    assert_eq!(report.version_of("a"), Some("1.0.0"));

    // Without metadata cache and network, the lock + store still replay it.
    let metadata = home.path().join("npm/registry");
    if metadata.exists() {
        std::fs::remove_dir_all(metadata).expect("clean metadata");
    }
    let offline = Installer::with_registry(&new.base, home.path()).offline();
    let report = offline
        .install(target.path(), &range, &InstallOptions::default())
        .await
        .expect("offline locked install");
    assert_eq!(report.version_of("a"), Some("1.0.0"));

    // A dist-tag is resolved fresh online: `latest` moves to 1.1.0.
    let tag = [PackageSpec::parse("a").expect("spec")];
    let report = Installer::with_registry(&new.base, home.path())
        .install(target.path(), &tag, &InstallOptions::default())
        .await
        .expect("tag install");
    assert_eq!(report.version_of("a"), Some("1.1.0"));
}

#[tokio::test]
async fn installs_a_git_subdirectory_spec() {
    if !git_available() {
        eprintln!("git is not installed; skipping git subdirectory test");
        return;
    }
    let mut routes = HashMap::new();
    registry(
        &mut routes,
        &[Package {
            name: "dep",
            version: "1.0.0",
            dependencies: &[],
        }],
    );
    let stub = start(routes);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let work = tempfile::tempdir().expect("work");
    let repo = work.path().join("monorepo");
    write_local_package(
        &repo,
        "monorepo-root",
        "0.0.0",
        &[],
        &[("README.md", "root\n")],
    );
    write_local_package(
        &repo.join("packages/plugin"),
        "sub-pkg",
        "0.2.0",
        &[("dep", "^1.0.0")],
        &[("index.js", "module.exports = 1;\n")],
    );
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    let commit = git(&repo, &["rev-parse", "HEAD"]);
    let spec = PackageSpec::parse(&format!(
        "git+{}#main::path:packages/plugin",
        git_file_url(&repo)
    ))
    .expect("spec");
    let installer = Installer::with_registry(&stub.base, home.path());
    let report = installer
        .install(target.path(), &[spec], &InstallOptions::default())
        .await
        .expect("install");
    assert_eq!(report.version_of("sub-pkg"), Some("0.2.0"));
    assert_eq!(report.version_of("dep"), Some("1.0.0"));
    assert!(
        target
            .path()
            .join("node_modules/sub-pkg/index.js")
            .is_file()
    );
    assert!(!target.path().join("node_modules/monorepo-root").exists());
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert_eq!(
        lock["packages"]["sub-pkg@0.2.0"]["source"]["subdir"],
        "packages/plugin"
    );
    assert!(
        lock["packages"]["sub-pkg@0.2.0"]["resolved"]
            .as_str()
            .is_some_and(
                |value| value.ends_with(&format!("::{commit}::path:packages/plugin"))
                    || value.ends_with(&format!("#{commit}::path:packages/plugin"))
            )
    );
}

#[tokio::test]
async fn selects_a_git_tag_for_a_semver_range() {
    if !git_available() {
        eprintln!("git is not installed; skipping git semver test");
        return;
    }
    let work = tempfile::tempdir().expect("work");
    let repo = work.path().join("tagged");
    write_local_package(
        &repo,
        "tagged-pkg",
        "1.0.0",
        &[],
        &[("index.js", "module.exports = 1;\n")],
    );
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "v1.0.0"]);
    git(&repo, &["tag", "v1.0.0"]);
    write_local_package(
        &repo,
        "tagged-pkg",
        "1.1.0",
        &[],
        &[("index.js", "module.exports = 2;\n")],
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "v1.1.0"]);
    git(&repo, &["tag", "v1.1.0"]);
    let head = git(&repo, &["rev-parse", "HEAD"]);
    let home = tempfile::tempdir().expect("home");
    let target = tempfile::tempdir().expect("target");
    let stub = start(HashMap::new());
    let installer = Installer::with_registry(&stub.base, home.path());
    let spec =
        PackageSpec::parse(&format!("git+{}#semver:^1.0.0", git_file_url(&repo))).expect("spec");
    let report = installer
        .install(target.path(), &[spec], &InstallOptions::default())
        .await
        .expect("install");
    assert_eq!(report.version_of("tagged-pkg"), Some("1.1.0"));
    let lock: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report.lock_path).expect("lock"))
            .expect("json");
    assert_eq!(
        lock["packages"]["tagged-pkg@1.1.0"]["source"]["commit"],
        head.as_str()
    );
}
