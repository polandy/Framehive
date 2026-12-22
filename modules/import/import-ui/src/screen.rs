// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::RefCell;
use std::rc::Rc;

use import::{
    DestinationProgress, GapChoice, GroupView, JobProgress, JobRequest, ListedFiles, LogLine,
    OverviewEntry, OverviewModel, QueuedJob, WaitReason,
};
use slint::{ComponentHandle, ModelRc, PlatformError, SharedString, VecModel};

use crate::binding::{DestinationData, EntryData, GroupData, ImportWindow, LogData, QueueData};

type StartHandler = Rc<RefCell<Option<Box<dyn Fn(Vec<JobRequest>)>>>>;

/// The import screen: an [`ImportWindow`] bound to an [`OverviewModel`]. Each action of
/// the window calls the model and shows its state again; the screen decides nothing.
pub struct ImportScreen {
    window: ImportWindow,
    on_start: StartHandler,
}

impl ImportScreen {
    /// Shows `model` in a new window.
    ///
    /// # Errors
    ///
    /// The platform's error when the window cannot be created.
    pub fn new(model: OverviewModel) -> Result<Self, PlatformError> {
        let window = ImportWindow::new()?;
        let model = Rc::new(RefCell::new(model));
        let on_start: StartHandler = Rc::new(RefCell::new(None));
        window.set_gap_labels(ModelRc::new(VecModel::from(
            GapChoice::ALL
                .map(|gap| SharedString::from(gap.label()))
                .to_vec(),
        )));
        bind_overview(&window, &model, &on_start);
        show_overview(&window, &model.borrow());
        Ok(Self { window, on_start })
    }

    /// The window, to show it and to bind `pause` and `cancel` of the progress view.
    #[must_use]
    pub fn window(&self) -> &ImportWindow {
        &self.window
    }

    /// Calls `handler` with the jobs to start when the import starts and every job code
    /// is valid (IMPORT-025.3 to .5).
    pub fn on_start(&self, handler: impl Fn(Vec<JobRequest>) + 'static) {
        *self.on_start.borrow_mut() = Some(Box::new(handler));
    }

    /// Switches to the progress view and shows `progress`.
    pub fn show_progress(&self, progress: &JobProgress) {
        show_job(&self.window, progress);
        self.window.set_show_progress(true);
    }
}

type Model = Rc<RefCell<OverviewModel>>;

/// Runs `action` on the model and shows the model again.
fn acting(
    window: &ImportWindow,
    model: &Model,
    action: impl Fn(&mut OverviewModel) + 'static,
) -> impl Fn() + 'static {
    let (weak, model) = (window.as_weak(), Rc::clone(model));
    move || {
        action(&mut model.borrow_mut());
        if let Some(window) = weak.upgrade() {
            show_overview(&window, &model.borrow());
        }
    }
}

fn bind_overview(window: &ImportWindow, model: &Model, on_start: &StartHandler) {
    bind_selection(window, model);
    bind_view(window, model);
    let (weak, model, on_start) = (window.as_weak(), Rc::clone(model), Rc::clone(on_start));
    window.on_start(move || {
        let Some(window) = weak.upgrade() else { return };
        match model.borrow().job_requests() {
            Ok(requests) => {
                window.set_error_text(SharedString::new());
                if let Some(handler) = on_start.borrow().as_ref() {
                    handler(requests);
                }
            }
            Err(error) => window.set_error_text(error.to_string().into()),
        }
    });
}

fn bind_selection(window: &ImportWindow, model: &Model) {
    let weak = window.as_weak();
    let toggled = Rc::clone(model);
    window.on_toggle_entry(move |key| {
        toggled.borrow_mut().toggle(key.as_str());
        if let Some(window) = weak.upgrade() {
            show_overview(&window, &toggled.borrow());
        }
    });
    window.on_select_all(acting(window, model, OverviewModel::select_all));
    window.on_select_none(acting(window, model, OverviewModel::select_none));
    let (weak, edited) = (window.as_weak(), Rc::clone(model));
    window.on_job_code_edited(move |group, text| {
        if let Ok(group) = usize::try_from(group) {
            edited.borrow_mut().set_job_code(group, text.as_str());
        }
        if let Some(window) = weak.upgrade() {
            window.set_selected_text(selected_text(&edited.borrow()).into());
        }
    });
}

fn bind_view(window: &ImportWindow, model: &Model) {
    let (weak, chosen) = (window.as_weak(), Rc::clone(model));
    window.on_gap_chosen(move |index| {
        let gap = usize::try_from(index)
            .ok()
            .and_then(|index| GapChoice::ALL.get(index));
        if let Some(gap) = gap {
            chosen.borrow_mut().set_gap(*gap);
        }
        if let Some(window) = weak.upgrade() {
            show_overview(&window, &chosen.borrow());
        }
    });
    let (weak, listed) = (window.as_weak(), Rc::clone(model));
    window.on_listed_chosen(move |new| {
        let files = if new {
            ListedFiles::New
        } else {
            ListedFiles::All
        };
        listed.borrow_mut().set_listed(files);
        if let Some(window) = weak.upgrade() {
            show_overview(&window, &listed.borrow());
        }
    });
    let (weak, ordered) = (window.as_weak(), Rc::clone(model));
    window.on_order_chosen(move |newest| {
        ordered.borrow_mut().set_newest_first(newest);
        if let Some(window) = weak.upgrade() {
            show_overview(&window, &ordered.borrow());
        }
    });
}

fn selected_text(model: &OverviewModel) -> String {
    let selected: usize = model
        .groups()
        .iter()
        .map(|group| group.selected_entries)
        .sum();
    format!("{selected} selected")
}

fn show_overview(window: &ImportWindow, model: &OverviewModel) {
    let groups = model.groups();
    window.set_source_name(
        groups
            .first()
            .map_or_else(SharedString::new, |g| g.source.as_str().into()),
    );
    window.set_gap_index(
        GapChoice::ALL
            .iter()
            .position(|gap| *gap == model.gap())
            .and_then(|index| i32::try_from(index).ok())
            .unwrap_or(0),
    );
    window.set_show_new(model.listed() == ListedFiles::New);
    window.set_selected_text(selected_text(model).into());
    window.set_groups(rows(groups.iter().map(group_data)));
}

fn rows<T: Clone + 'static>(items: impl Iterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items.collect::<Vec<T>>()))
}

fn group_data(group: &GroupView) -> GroupData {
    GroupData {
        day: group.day.as_str().into(),
        range: group.range.as_str().into(),
        summary: format!("{} files", group.file_count).into(),
        job_code: group.job_code.as_str().into(),
        entries: rows(group.entries.iter().map(entry_data)),
    }
}

fn entry_data(entry: &OverviewEntry) -> EntryData {
    EntryData {
        key: entry.key.as_str().into(),
        title: entry.title().into(),
        time: entry
            .captured
            .map_or_else(String::new, |time| {
                format!("{:02}:{:02}", time.hour(), time.minute())
            })
            .into(),
        selected: entry.selected,
        imported: entry.imported,
    }
}

fn show_job(window: &ImportWindow, progress: &JobProgress) {
    let job_code = progress
        .job_code
        .as_deref()
        .map_or_else(String::new, |code| format!(" · Job {code}"));
    window.set_profile_text(format!("Profile {}{job_code}", progress.profile).into());
    window.set_files_text(progress.files_text().into());
    window.set_percent(i32::try_from(progress.percent()).unwrap_or(100));
    window.set_throughput(progress.throughput.as_str().into());
    window.set_remaining(progress.remaining.as_str().into());
    window.set_source_text(progress.source.as_str().into());
    window.set_destination(destination_data(&progress.destination));
    window.set_backups(rows(progress.backups.iter().map(destination_data)));
    window.set_queue(rows(progress.queue.iter().map(queue_data)));
    window.set_log(rows(progress.log.iter().map(log_data)));
    window.set_warnings_text(warnings_text(progress.warnings()).into());
    window.set_waiting_text(
        progress
            .waiting
            .as_ref()
            .map_or_else(String::new, waiting_text)
            .into(),
    );
    let (release_text, safe) = release_text(progress);
    window.set_release_text(release_text.into());
    window.set_release_safe(safe);
}

fn destination_data(destination: &DestinationProgress) -> DestinationData {
    DestinationData {
        name: destination.name.as_str().into(),
        verified: format!("{} verified", destination.verified).into(),
    }
}

fn queue_data(job: &QueuedJob) -> QueueData {
    QueueData {
        description: job.description.as_str().into(),
        waiting: job
            .waiting
            .as_ref()
            .map_or_else(String::new, waiting_text)
            .into(),
    }
}

fn log_data(line: &LogLine) -> LogData {
    LogData {
        time: line.time.as_str().into(),
        subject: line.subject.as_str().into(),
        state: line.state.as_str().into(),
        warning: line.warning,
    }
}

fn warnings_text(count: usize) -> String {
    match count {
        0 => String::new(),
        1 => "1 warning".to_owned(),
        count => format!("{count} warnings"),
    }
}

fn waiting_text(wait: &WaitReason) -> String {
    format!(
        "waiting for {}, numbers {} reserved",
        wait.reason, wait.reserved
    )
}

/// The end line of a finished job and whether it says the source can be formatted.
fn release_text(progress: &JobProgress) -> (String, bool) {
    let Some(release) = &progress.release else {
        return (String::new(), false);
    };
    if release.safe_to_format {
        return (format!("{} can be formatted", progress.source), true);
    }
    let names: Vec<String> = release
        .not_saved
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    (
        format!(
            "{} is not released yet: {} not saved everywhere",
            progress.source,
            names.join(", ")
        ),
        false,
    )
}
