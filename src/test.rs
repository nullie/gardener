use std::path::Path;

use tempdir::TempDir;

use crate::decl;

pub(crate) struct TestDir {
    tempdir: tempdir::TempDir,
}

impl TestDir {
    pub(crate) fn new(entries: &[&str]) -> Self {
        let tempdir = TempDir::new("gardener-test").expect("couldn't create temporary dir");

        for &entry in entries {
            let (path, is_dir) = if let Some(without_suffix) = entry.strip_suffix('/') {
                (without_suffix, true)
            } else {
                (entry, false)
            };

            let path = tempdir.path().join(path);

            if is_dir {
                std::fs::create_dir_all(path).expect("failed to create dir");
            } else {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).expect("failed to create parent dir");
                }
                std::fs::File::create_new(path).expect("failed to create file");
            }
        }

        Self { tempdir }
    }

    pub(crate) fn path(&self) -> &Path {
        self.tempdir.path()
    }
}

pub(crate) struct TestTree<P> {
    tree: decl::tree::Tree<P>,
}

impl<P: Copy + std::fmt::Debug> TestTree<P> {
    pub(crate) fn new() -> Self {
        Self {
            tree: decl::tree::Tree::new(),
        }
    }

    pub(crate) fn dir(&mut self, path: &str, owns_contents: bool, props: P) {
        let path_type = decl::PathType::Dir(decl::DirProps { owns_contents });

        self.tree
            .add_path(Path::new(path), path_type, props)
            .expect("add_path failed")
    }

    pub(crate) fn file(&mut self, path: &str, props: P) {
        let path_type = decl::PathType::File(decl::FileType::Regular);

        self.tree
            .add_path(Path::new(path), path_type, props)
            .expect("add_path failed")
    }
}
