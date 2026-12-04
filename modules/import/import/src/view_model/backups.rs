// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

/// What an answer at the backup destination prompt asks for (CLI-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupAnswer {
    /// An empty answer: leave the list as it is.
    Done,
    /// A folder to add, as typed; the caller resolves it against its folders.
    Add(String),
    /// The number, counted from 1, of the backup destination to remove.
    Remove(usize),
    /// Digits that name no backup destination.
    NoSuchBackup,
}

impl BackupAnswer {
    /// Reads `answer` for a list of `count` backup destinations. An answer of digits is
    /// the number of a backup destination; a folder named by digits is typed as `./<n>`.
    #[must_use]
    pub fn parse(answer: &str, count: usize) -> Self {
        if answer.is_empty() {
            return Self::Done;
        }
        if !answer.bytes().all(|byte| byte.is_ascii_digit()) {
            return Self::Add(answer.to_owned());
        }
        match answer.parse::<usize>() {
            Ok(number) if (1..=count).contains(&number) => Self::Remove(number),
            _ => Self::NoSuchBackup,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// spec: CLI-006.1
    #[test]
    fn a_folder_is_added() {
        assert_eq!(
            BackupAnswer::parse("/mnt/backup", 0),
            BackupAnswer::Add("/mnt/backup".to_owned())
        );
    }

    /// spec: CLI-006.2
    #[test]
    fn a_number_in_range_removes_that_backup() {
        assert_eq!(BackupAnswer::parse("2", 2), BackupAnswer::Remove(2));
    }

    /// spec: CLI-006.2
    #[test]
    fn a_number_out_of_range_names_no_backup() {
        assert_eq!(BackupAnswer::parse("0", 2), BackupAnswer::NoSuchBackup);
        assert_eq!(BackupAnswer::parse("3", 2), BackupAnswer::NoSuchBackup);
        assert_eq!(
            BackupAnswer::parse("99999999999999999999999", 2),
            BackupAnswer::NoSuchBackup
        );
    }

    /// spec: CLI-006.1
    #[test]
    fn an_empty_answer_is_done() {
        assert_eq!(BackupAnswer::parse("", 1), BackupAnswer::Done);
    }
}
