# Code signing policy

## Program status

Application to the SignPath Foundation open-source code-signing program is being prepared. No Waymark release is currently signed by SignPath Foundation. The existing GitHub Releases artifacts remain unsigned unless their release notes explicitly state otherwise.

**Free code signing provided by SignPath.io, certificate by SignPath Foundation**

If accepted, Waymark intends to use the SignPath Foundation certificate for future Windows release artifacts. SignPath Foundation is the certificate publisher; it is not a certificate issued to the individual maintainer. Every release signing request will be reviewed and manually approved before publication.

## Project and scope

- Project: Waymark
- Repository: https://github.com/m4rshal/waymark
- License: MIT
- Supported platforms: Windows x64
- Artifacts intended for signing: Waymark CLI executable and the Waymark Setup executable, built from this repository's source code.
- Distribution: GitHub Releases. WinGet manifests refer to the corresponding GitHub Release assets.

Only binaries built from this repository's source code and release workflow will be submitted for signing. Third-party binaries will not be signed using the Waymark signing subscription.

## Team roles

Waymark is currently maintained by one repository owner. The following responsibilities are assigned explicitly to that maintainer:

| Role | Member | Responsibility |
| --- | --- | --- |
| Authors / Committers | [m4rshal](https://github.com/m4rshal) | Maintains the source code, build scripts, release workflow and repository. |
| Reviewers | [m4rshal](https://github.com/m4rshal) | Reviews and decides on pull requests from contributors who are not committers before merge. |
| Approvers | [m4rshal](https://github.com/m4rshal) | Reviews the source revision, build result and release artifact, then manually approves each signing request. |

All project members must use multi-factor authentication for GitHub and SignPath access. The project will not accept an automated signing request without maintainer review and approval.

## Build and release integrity

The intended signing pipeline uses GitHub-hosted GitHub Actions runners. Release binaries must be built from the tagged source revision in this repository, uploaded as workflow artifacts, submitted through SignPath's GitHub trusted build integration, and retrieved only after signing completes.

The release process will verify the Authenticode signature and timestamp before publishing the signed artifacts. Product name and version metadata will be set to Waymark and the matching release version and enforced by the SignPath artifact configuration.

## Privacy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

Waymark runs locally. It does not include telemetry or send bookmark data to a developer-controlled service. The installer writes the Waymark PowerShell module to the current user's Documents module directories, registers the per-user uninstall entry under HKCU, and stores its uninstaller under the user's LocalAppData directory. It does not require administrator privileges and does not modify the user's PowerShell profile or PATH. Explorer and network paths are accessed only when explicitly requested by the user.

## Installation and removal

Installation, update, repair, status and uninstallation instructions are documented in the [README](../README.md) and [CLI installer documentation](installer.md). The installer provides an uninstall command and registers a per-user uninstall entry in Windows Settings.

## Current release status

- [Waymark v0.3.0](https://github.com/m4rshal/waymark/releases/tag/v0.3.0) is an unsigned release.
- The SignPath Foundation application is being prepared.
- Signed releases will be published only after the application is accepted and the trusted build/signing workflow is configured.
