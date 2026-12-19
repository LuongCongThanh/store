# Installed copies follow releases instead of main

The install scripts and `dt update` take the latest published GitHub Release, not `main`. The skill text and the `dt` it calls must match; on `main` they can differ between two releases, and then the text names commands the downloaded `dt` does not have. A tag alone does not count, because its binaries may still be building or may have failed to build. `DT_REF` names any other branch or tag, which is also the way back to an older version.

`dt update` runs the install script of the version it moves to, so a mistake in an old version cannot block the way to its fix. There is no list of the projects on a machine: one global copy serves them all, and a project with its own copy updates it with `--project`.

## Consequences

- An improvement reaches other machines only with a release, so releases must be frequent and small.
- An update stops, with nothing changed, at uncommitted changes, unpushed commits or a development branch. It never stashes or resets. The machine where the skill is developed still uses every edit at once ([ADR 0002](0002-one-source-folder-for-three-agents.md)).
- It never goes back to an older version on its own.
- Project hooks keep their pinned version ([ADR 0008](0008-distribute-dt-and-cache-project-hooks.md)); the update only prints how to upgrade them.
- `start-run` does not look for a new version, so a ticket never waits for the network.
