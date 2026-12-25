// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust_cli::system::ports::file_store::FileStore;
use slug4rust_cli::system::ports::store_failure::StoreFailure;
use std::cell::RefCell;
use std::collections::BTreeMap;

// Files held in memory, by path, and the copies and directories made; one
// that refuses every write if asked to.
pub struct FakeFileStore {
    files: RefCell<BTreeMap<String, String>>,
    copies: RefCell<Vec<(String, String)>>,
    directories: RefCell<Vec<String>>,
    refuses_writes: bool,
}

impl FakeFileStore {
    pub const fn new() -> Self {
        Self {
            files: RefCell::new(BTreeMap::new()),
            copies: RefCell::new(Vec::new()),
            directories: RefCell::new(Vec::new()),
            refuses_writes: false,
        }
    }

    pub const fn refusing_writes(mut self) -> Self {
        self.refuses_writes = true;
        self
    }

    pub fn with(self, path: &str, text: &str) -> Self {
        self.files
            .borrow_mut()
            .insert(String::from(path), String::from(text));
        self
    }

    pub fn copies(&self) -> Vec<(String, String)> {
        self.copies.borrow().clone()
    }

    pub fn directories(&self) -> Vec<String> {
        self.directories.borrow().clone()
    }

    pub fn file(&self, path: &str) -> Option<String> {
        self.files.borrow().get(path).cloned()
    }

    pub fn put(&self, path: &str, text: &str) {
        self.files
            .borrow_mut()
            .insert(String::from(path), String::from(text));
    }
}

impl FileStore for FakeFileStore {
    fn copy(&self, from: &str, to: &str) -> Result<(), StoreFailure> {
        self.copies
            .borrow_mut()
            .push((String::from(from), String::from(to)));
        Ok(())
    }

    fn create_directory(&self, path: &str) -> Result<(), StoreFailure> {
        self.directories.borrow_mut().push(String::from(path));
        Ok(())
    }

    fn read(&self, path: &str) -> Result<Option<String>, StoreFailure> {
        Ok(self.file(path))
    }

    fn remove(&self, path: &str) -> Result<(), StoreFailure> {
        self.files.borrow_mut().remove(path);
        Ok(())
    }

    fn write(&self, path: &str, text: &str) -> Result<(), StoreFailure> {
        if self.refuses_writes {
            return Err(StoreFailure {
                path: String::from(path),
                reason: String::from("refused by the fake"),
            });
        }
        self.put(path, text);
        Ok(())
    }
}
