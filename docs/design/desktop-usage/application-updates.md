# Software updates

## Settings and notifications

Update settings are separate from collection, price refresh and system tasks. Automatic
checks default to daily; users can choose every application launch, daily, weekly or
manual only. Daily and weekly mean elapsed 24 hours and seven days since the last
successful check, persisted across launches. Failed automatic requests have a one-hour
retry delay. GUI startup and a minute timer check deadlines; headless collection never
checks or installs updates. Manual checks bypass deadlines. Checks and downloads share
one operation slot.

Automatic downloads default on for new settings and missing fields. Preserve an explicitly
saved false value. With automatic downloads disabled a discovered release prompts Download;
otherwise the application downloads and verifies the matching package, then
prompts Install update or Restart and update. Installation always needs an explicit
click. A global notice and Settings > Software updates show version, package type, downloaded
bytes, total bytes, progress, cancellation and errors. Switching pages preserves progress.
Successful checks display their time. Settings changes save automatically.

If installation returns `application_busy_retry_update`, the verified package stays ready.
Both the notice and Settings keep Install update or Restart and update available and
prompt the user to retry installation later without downloading the package again.

If the current package fails to download, Download update changes to Retry update
download. If installation fails for a reason other than a busy application, Retry
update download replaces the install button even if the package still shows as ready.
After the new download passes verification, the user must click the install button again.
Check or cancellation errors remain visible without replacing the installation action for a ready
package. A previous helper error retained after a later successful check does not replace the
actions for the current status.

The settings section is Software updates in English, `软件更新` in Simplified Chinese and
`軟體更新` in Traditional Chinese. Other locales follow their own software interface usage.
Dismiss notification hides the current notice until its phase, version, package or error
changes. Update controls remain available in Settings; dismissal does not schedule a reminder.

### System notifications

System notifications default on and have a separate saved switch in Software updates.
After either a manual or automatic check validates a newer stable release, the GUI process
submits a localized notification containing the application name and version. This also
works while the Windows window is hidden in the tray. No notification is sent for a failed,
cancelled, unchanged or older release, or by headless collection. Download and installation
consent remain independent; a notification never starts installation.

Store the highest successfully submitted version per executable and application database.
Repeated checks and restarts do not repeat that version. Each version has at most three total
submission attempts (the initial attempt plus two retries), persisted before calling the OS.
Unsuccessful attempts have a one-hour retry interval, including manual checks. Restarting,
toggling the notification switch, clock rollback and alternating release versions cannot
reset a version's budget. Exhaustion stops notification submission for that version and shows
a separate notice; a different version has its own budget. Legacy attempts with no count
have an unknown retry history and conservatively exhaust that version's budget on migration.
Do not mark a rejected submission as delivered. A crash between submission and saving success
may consume an attempt and permit another only within the remaining budget. Concurrent checks
serialize notification delivery without holding the statistics database lock during
operating-system calls. Notification failure is
shown separately from update failure and cannot prevent downloads or replace update status.

Windows uses WinRT Toast notifications with a per-executable application ID and an owned
current-user registration, so installed and portable copies have their own LLM Usage identity.
Only that identity's registration is created or cleaned up; system notification preferences
are never changed. The notification opens the official release page when clicked, without
installing anything. macOS uses UserNotifications under the actual application bundle identity
and requests normal system authorization when needed; a raw executable lacks that identity.
Linux uses the session bus's `org.freedesktop.Notifications` service. Missing desktop services,
denied permissions and operating-system failures retain the application notice. Focus modes
and banner/history policies remain controlled by the operating system; API acceptance does
not prove that the user saw a banner. Native submission runs outside the update worker so
permission dialogs or a stalled desktop service do not block update checks and downloads.

Verify persisted deduplication, new versions, disabled settings, old settings defaults,
concurrent checks, capped failed/interrupted submissions across database reopen, version
alternation, legacy history, storage errors, clock rollback and localization. Native
Windows acceptance uses a unique owned test identity, reads back its notification history,
and removes only that test notification and registration. Linux/macOS desktop acceptance is
recorded independently from compilation and simulated delivery.

## Release and package identity

The primary source is the public HTTPS GitHub Releases API for `owent/llm-usage`. Use the latest
published stable release, strict semantic version comparison and exact asset names.
Never downgrade, cross architectures or switch installation types. A Windows NSIS
installation selects `LLMUsage_<version>_x64-setup.exe`; a portable installation selects
`LLMUsage-<version>-<platform>-<arch>-portable.tar.zst`.

New portable archives contain `llmusage-package.json` with schema, version, platform,
architecture, executable and managed top-level entries. Its native executable must resolve
to the running executable. Windows installed identity is checked against the NSIS registry
InstallLocation, MainBinaryName and DisplayVersion, using the actual executable path. Unidentified raw
binaries and unsupported installed package formats cannot automatically select an asset.
Development builds therefore require a packaged copy to exercise installation.

Version discovery is independent of installation identity. Development builds and
unidentified executables can check the public stable version and show availability,
without choosing an installer/portable asset. They cannot download or install through
the updater. Development builds explain this restriction with a localized notice.
Automatic checks follow the saved schedule in this mode; automatic download requires
a verified package identity and a selected asset.

Requests send an application User-Agent and public release identifiers only, without usage,
local paths, credentials or account identifiers. Production endpoints and redirects are
restricted to GitHub HTTPS release infrastructure and the exact documentation metadata
URL below. Read bounded metadata and stream bounded
downloads to disk. Verify exact size and the GitHub API asset SHA-256 before extraction,
again before applying, and when reusing a completed download after restart. Missing digests,
duplicate assets, mismatched URLs, versions or sizes fail closed. A `.part` file is never
installable; interrupted downloads restart from byte zero.

If the GitHub metadata request fails (including HTTP 403/429, timeout or unreadable/oversize
responses), try `https://llm-usage.atframe.work/updates/latest.json` once. Do not retry the
GitHub API immediately or use the fallback to bypass invalid versions/assets in a successful
API response. Cancellation is checked between requests. Both sources failing preserve
both error codes. Metadata is limited to 1 MiB and metadata redirects to other URLs are refused.

The site snapshot has schema 1, repository `owent/llm-usage`, UTC `generated_at` and a
minimal public release with exact asset names, GitHub URLs, sizes and SHA-256 digests.
Reject snapshots older than seven days or more than five minutes in the future. The site
still references GitHub downloads; it does not mirror installers. Asset selection and
size/digest validation are identical for both metadata sources. Trust extends to HTTPS
and this repository's documentation publication, without an independent publisher signature.

Documentation CI refreshes the snapshot on main publication, daily and on published/edited/
unpublished/deleted Releases. Release events build current main, preserving its source
revision rather than deploying an old tag's documentation. The generator requires all six
portable assets and Windows x64 NSIS to be uploaded with valid digests before publishing
metadata. CI authenticates only the GitHub read using its scoped token; the token never
enters the feed or documentation requests. Failed refresh can reuse a still-valid site or
committed snapshot without changing its original generation time. If none is valid, existing
publication remains unchanged. Normal local documentation builds can use the committed
snapshot offline; desktop clients still reject it after expiry.

This design trusts HTTPS and the repository's GitHub release ownership. SHA-256 detects
corruption and asset changes; it is not an independent publisher signature. Existing CI
already verifies GitHub's uploaded asset digests. Tauri's standard updater additionally
requires publisher keys but does not support the current Windows portable tar.zst packages;
adopting that protocol would require another package format and a managed signing key.

## Applying updates

NSIS updates use the existing `/UPDATE /P` mode and the original installation directory;
the installer handles privileges and must register the requested version after exiting.
It preserves data and owned task consent.
Portable updates stage on the target filesystem, retain a backup and replace managed
package entries at their existing paths. Unknown files at the package root are preserved;
a newly introduced managed entry must not overwrite an existing unrelated file. Application
data and system credentials remain in their existing per-user locations.

Portable extraction rejects traversal, absolute paths, duplicate members, hard links,
special files and escaping symbolic links, and bounds expanded bytes and entry counts.
Internal Unix symlinks are created after regular members; final resolution rejects dangling,
cyclic or escaping links. Package metadata and native
architecture are verified before a restart can be offered.

An auxiliary instance enters update mode before database initialization, receiver or GUI
startup. On Windows it runs a copy of the current executable outside managed entries;
on Unix it can keep the running inode while replacing package files. It acquires a target
lock and signals readiness before the parent exits, waits for the parent with a deadline,
then applies the prepared plan. A journal records original entry presence before any
rename. Replacement failures restore the original entries. Interrupted journals are
recovered under the same target lock. The last backup and result remain available; a new
process launch alone does not prove that the updated GUI or database started successfully.
Database migrations keep their existing consistent-backup rules. File rollback does not
silently restore or discard a user's database.

Existing regular files use Windows `ReplaceFileW` with a same-volume backup, or a Unix
backup link and rename. Directory changes still require journal recovery between renames.
If an interrupted Windows replacement leaves the main executable missing, open the retained
`.llmusage-update/helper.exe` to restore the original files and launch the application.

Installation requires idle collection and exclusive access to the database writer. After an explicit
click, pause automatic collection cooperatively and wait up to ten seconds for it and
the current writer to finish. Keep the wait cancellable and block new collection and
maintenance during preparation. Leave manual collection and database maintenance
undisturbed. If either is active or the wait expires, return to the ready state.
Restart retains the current data directory. Headless and background tasks keep the same executable
path. Disk-space, permission, antivirus locking, helper launch, timeout, hash, extraction,
installer and relaunch failures are shown explicitly, including saved helper failures after
relaunch. Cancellation is available during check/download/preparation, before any files are
installed; a blocked network read returns within its bounded request timeout.

## Verification

Regress defaults and old settings, persisted deadlines and clock rollback, manual checks,
concurrent operations, stable version ordering, both architectures, exact installer/portable
selection, unknown identity, malformed metadata, redirects, missing digests, truncation,
corruption, cancellation, cache reuse, malicious archives, collisions, replacement rollback
and interrupted journals. Browser checks cover settings, global progress and explicit
installation. Native Windows tests use isolated packaged copies and independent synthetic
databases; record helper file replacement and actual NSIS lifecycle separately. Linux/macOS
CI verifies portable layout and platform code; local Windows results do not establish their
desktop update acceptance. A public newer-version upgrade requires a subsequently published
release and is recorded separately from injected release metadata.

## Source references

Retrieved on 2026-10-08:

- [Tauri updater](https://v2.tauri.app/plugin/updater/): supported artifacts, mandatory
  signatures, separate download/install and Windows installer modes.
- [GitHub releases](https://docs.github.com/en/rest/releases/releases?apiVersion=2026-03-10):
  latest stable release and unauthenticated public access.
- [GitHub release assets](https://docs.github.com/en/rest/releases/assets?apiVersion=2026-03-10):
  asset names, uploaded state, size, digest and download URL.
- [Windows file replacement](https://learn.microsoft.com/en-us/windows/win32/fileio/moving-and-replacing-files):
  replacing files and keeping originals.
- [ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew):
  same-volume replacement/backup, preserved attributes and partial-failure states.
- Repository `desktop/scripts/portable.mjs`, NSIS template pinned to tauri-cli-v2.12.4,
  and `.github/workflows/ci.yml`; live v0.2.2 release metadata verified all seven package
  sizes and SHA-256 digests.

Additional references checked on 2026-10-09:

- [GitHub REST rate limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api):
  HTTP 403/429 and bounded retry behavior; no immediate API retry on failure.
- [Release workflow events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#release):
  release events use the tag revision.
- [Triggering workflows](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow):
  explicit workflow_dispatch can trigger a workflow with GITHUB_TOKEN.
- [Workflow dispatch API](https://docs.github.com/en/rest/actions/workflows#create-a-workflow-dispatch-event):
  main ref selection and scoped Actions write permission.

Notification references checked on 2026-10-20:

- [Tauri notifications](https://v2.tauri.app/plugin/notification/):
  Windows installed-app limitation.
- [Microsoft Toolkit ToastNotifierCompat](https://github.com/CommunityToolkit/WindowsCommunityToolkit/blob/main/Microsoft.Toolkit.Uwp.Notifications/Toasts/Compat/ToastNotifierCompat.cs):
  first Show precedes querying an unpackaged app's notification setting.
- [Windows desktop notification options](https://learn.microsoft.com/cs-cz/windows/apps/design/shell/tiles-and-notifications/toast-desktop-apps):
  protocol activation with a stub CLSID.
- [mac-usernotifications](https://docs.rs/mac-usernotifications/0.3.1/mac_usernotifications/):
  signed bundle identity, authorization and asynchronous delivery through UserNotifications.
- [Desktop Notifications Specification](https://specifications.freedesktop.org/notification/latest/):
  Linux session D-Bus delivery.
