# Security policy

## Reporting a vulnerability

Please **do not** report security problems in public GitHub issues, discussions or pull requests.

Report them privately by e-mail to **getgigexpand@gmail.com** with:

- a description of the problem and its impact,
- the GigExpand version and Windows version,
- steps to reproduce (a proof of concept if you have one),
- whether the problem is already public.

You will get an acknowledgement within 7 days. We will keep you informed while the problem is
investigated and fixed, and credit you in the release notes unless you ask us not to.
Please give us a reasonable time to release a fix before disclosing the problem publicly.

If GitHub private vulnerability reporting is enabled for `github.com/gigexpand/gigexpand-2`,
you may use it instead of e-mail.

## Supported versions

Until version 1.0, only the latest release receives security fixes.

## Scope

In scope: the GigExpand app, its installer, and the way it configures and runs the bundled
rclone engine (for example: the local control API, stored credentials, log redaction).

Problems in rclone or WinFsp themselves should also be reported to those projects
(<https://github.com/rclone/rclone/security>, <https://github.com/winfsp/winfsp/security>).
We will update the bundled versions as soon as fixes are available.

## Design notes relevant to security

- GigExpand has no servers. The engine's control API listens on `127.0.0.1` only, on a random
  port, protected by a random per-session user name/password that is passed to the engine via
  environment variables (not the command line).
- Passwords and sign-in tokens are redacted from log files.
