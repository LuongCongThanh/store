# Support both Git and npx for companion skills

The Rust installer will support installing and updating companion skills through Git and through `npx skills`. Git lets teams set up the skill without Node.js, while the optional npx path preserves existing installations and update workflows.

## Installer defaults

Use Git for fresh installations unless the user selects npx. Check existing project and user installations before adding a companion. Reuse a visible installation and update it through its original method when known. If ownership is ambiguous, report the conflicting paths and ask which one to manage before writing. Never silently install a second copy or switch methods after a failed update.
