// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::system::ports::store_failure::StoreFailure;

// Where the subcommand makes its work directory and copies the profile target
// into it, reads what a run wrote and reads and writes budgets: the disk, or a
// test's fake. A file not there is
// read as none and removed as done; a directory already there is made.
pub trait FileStore {
    fn copy(&self, from: &str, to: &str) -> Result<(), StoreFailure>;
    fn create_directory(&self, path: &str) -> Result<(), StoreFailure>;
    fn read(&self, path: &str) -> Result<Option<String>, StoreFailure>;
    fn remove(&self, path: &str) -> Result<(), StoreFailure>;
    fn write(&self, path: &str, text: &str) -> Result<(), StoreFailure>;
}
