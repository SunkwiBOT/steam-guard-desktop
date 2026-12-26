use guard_core::error_code::ErrorCode;
use steam_kit::error_code::ErrorCode as KitCode;
use steam_kit::folders::Folders;
use steam_kit::logging;

use crate::app::GuardApp;
use crate::dto::{CreatedFolderDto, SnapshotDto};
use crate::profiles::is_listed;

impl GuardApp {
    pub fn create_folder(
        &self,
        name: &str,
        color: Option<&str>,
        icon: Option<&str>,
    ) -> Result<CreatedFolderDto, ErrorCode> {
        logging::run("create_folder", || {
            let folder_id = self.change_folders(|folders| folders.create(name, color, icon))?;

            Ok(CreatedFolderDto {
                folder_id,
                snapshot: self.snapshot(),
            })
        })
    }

    pub fn update_folder(
        &self,
        id: &str,
        name: &str,
        color: Option<&str>,
        icon: Option<&str>,
    ) -> Result<SnapshotDto, ErrorCode> {
        logging::run("update_folder", || {
            self.change_folders(|folders| folders.update(id, name, color, icon))?;
            Ok(self.snapshot())
        })
    }

    pub fn delete_folder(&self, id: &str) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("delete_folder", |settings| {
            settings.folders.delete(id);
        })
    }

    pub fn assign_folder(
        &self,
        steam_id: &str,
        folder_id: Option<&str>,
    ) -> Result<SnapshotDto, ErrorCode> {
        self.change_listed_account("assign_folder", steam_id, |folders| {
            folders.assign(steam_id, folder_id);
        })
    }

    pub fn set_account_color(
        &self,
        steam_id: &str,
        color: Option<&str>,
    ) -> Result<SnapshotDto, ErrorCode> {
        self.change_listed_account("set_account_color", steam_id, |folders| {
            folders.set_account_color(steam_id, color);
        })
    }

    pub fn set_folder_color(
        &self,
        id: &str,
        color: Option<&str>,
    ) -> Result<SnapshotDto, ErrorCode> {
        logging::run("set_folder_color", || {
            self.change_folders(|folders| folders.set_color(id, color))?;
            Ok(self.snapshot())
        })
    }

    pub fn set_folder_icon(&self, id: &str, icon: Option<&str>) -> Result<SnapshotDto, ErrorCode> {
        logging::run("set_folder_icon", || {
            self.change_folders(|folders| folders.set_icon(id, icon))?;
            Ok(self.snapshot())
        })
    }

    // ! Changed and saved under the same lock: a folder found is still there when it is written.
    fn change_folders<T>(
        &self,
        change: impl FnOnce(&mut Folders) -> Result<T, KitCode>,
    ) -> Result<T, ErrorCode> {
        let mut inner = self.lock();
        let mut folders = inner.settings.data().folders.clone();
        let changed = change(&mut folders)?;
        inner
            .settings
            .update(|settings| settings.folders = folders)?;

        Ok(changed)
    }

    // ! What is kept about an account no page lists could never be seen nor removed.
    fn change_listed_account(
        &self,
        action: &'static str,
        steam_id: &str,
        change: impl FnOnce(&mut Folders),
    ) -> Result<SnapshotDto, ErrorCode> {
        logging::run(action, || {
            {
                // ! Held during the save, so a removal cannot slip between the check and the write.
                let authenticator = self.authenticator();
                if !is_listed(&authenticator, steam_id) {
                    return Err(ErrorCode::AuthenticatorMissing);
                }
                self.update_settings(|settings| change(&mut settings.folders))?;
            }

            Ok(self.snapshot())
        })
    }
}
