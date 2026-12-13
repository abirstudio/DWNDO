# Security

## Supported versions

DWNDO 0.1.x is the supported line for Windows 10/11 x64. Older builds receive no security updates.

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.

Use GitHub's private vulnerability reporting: go to the repository's **Security** tab, choose **Advisories**, then **Report a vulnerability**. Include:

- the affected version and Windows build;
- steps to reproduce, or a proof of concept;
- the impact you believe it has;
- any suggested fix, if you have one.

You will get an acknowledgement as soon as possible. Please allow time to investigate before disclosing publicly; coordinated disclosure is appreciated.

## Scope

In scope:

- the DWNDO application, CLI, native messaging host and MCP server in this repository;
- the browser extension in `extension/`;
- the installer and portable packages built from this repository;
- the update mechanism and release signing.

Out of scope:

- vulnerabilities in third-party libraries that have no exploitable path in DWNDO (report them upstream as well);
- problems that require an already-compromised machine or administrator rights;
- social engineering, spam or denial-of-service against GitHub;
- the upstream Mister Download Manager project itself.

## Security model

- DWNDO runs with the user's rights. It does not install a service or a kernel driver.
- The default install is per-user; administrator rights are optional.
- Browser integration uses native messaging manifests restricted to the extension IDs in the source.
- The inherited updater verifies a SHA-256 list signed by a release key. DWNDO 0.1.0 has no DWNDO-specific key yet, so 0.1.0 releases do not update themselves automatically; **Check for updates** only reads the latest release page.
- No telemetry or analytics is sent. Network access is used for downloads, update checks, and features the user explicitly starts.

## Release signing

- Windows binaries and the installer: optional Authenticode signing through the `CODESIGN_PFX_BASE64` and `CODESIGN_PASSWORD` repository secrets. The 0.1.0 artifacts are unsigned, and the release notes say so rather than hiding it.
- Update metadata: the inherited updater checks a detached signature over `SHA256SUMS.txt`, but no DWNDO release key is provisioned and the workflow does not sign the list. The 0.1.0 checksum list is unsigned, so automatic updates stay off.
