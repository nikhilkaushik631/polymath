# Developer workflows

Open **Utilities → Developer** for Git Command Reference, Gitignore Generator
and Cron Expression Helper. These native workspaces work locally and retain
separate drafts when you switch tools. The signed development candidate at
`dist/Polymath.app` passed the [focused verification](testing/developer-workflows-validation.json).
These features are not yet delivered in the installed app or DMG.

## Find and copy Git commands

Enter a search or choose a category, then select **Find commands** to filter
the 38 commands. Each entry explains the command and
shows its exact syntax, with a concrete example where useful. Use **Copy command**
or **Copy example** beside the text you need. Replace placeholders such as
`<branch>` before using a copied command in your terminal. Entries identify
commands that discard changes or rewrite history.

## Generate a .gitignore file

Select from 20 language, framework, operating-system and editor templates.
The initial selection is Node.js, Next.js, macOS and VS Code. Add project-specific
patterns under **Custom ignore rules**, then choose **Generate .gitignore**.
Review the preview before **Copy result** or **Save .gitignore**. The preview
shows up to 16 KiB; Copy and Save retain the complete file.

Selected templates keep their selection order. Custom patterns retain meaningful
spaces, escaped characters, duplicate rules and negation order; CRLF line endings
become LF. Repeated patterns across templates are retained because removing them
can alter precedence. Empty templates and custom input produce an empty file.
Saving uses the system destination picker and suggests `.gitignore`; it does not
change any repository automatically. macOS may ask you to confirm a name beginning
with a period; choose **Use “.”** to keep `.gitignore`. Gitignore rules do not
untrack existing tracked files.

## Preview a Cron schedule

Enter five fields (`minute hour day month weekday`) or six fields with seconds
first. Presets and an optional field editor help construct expressions. Names,
lists, ranges, positive steps and common calendar macros are supported. Choose
**Calculate next runs** to see the explanation and upcoming times; use
**Copy expression** for the schedule itself.

Blank schedule options use the Mac's local timezone and the current time when
you calculate. Set an explicit IANA zone and RFC3339 reference instant for a
repeatable preview. Bundled IANA 2026f data supports offline timezone conversion.
Results distinguish repeated daylight-saving times by their offsets,
skip nonexistent local times and search strictly after the reference instant.
If the local timezone cannot be resolved, a visible notice identifies the UTC
fallback. Choose a timezone in Schedule options to override it.

The default preview contains up to eight runs, with a maximum of 32 and an
eight-calendar-year search horizon. Sparse or impossible schedules may return
fewer runs. The horizon uses calendar arithmetic: a nonexistent boundary moves
forward through the clock gap; a repeated boundary uses its earlier instant.
The displayed dialect uses OR for two restricted day fields and
treats stepped wildcards as restricted; this differs from Cronie. It is an
expression helper, not a scheduler or a full Quartz/system-crontab parser.

See the [behavior contract](testing/developer-workflow-contract.md) and
[independent cases](testing/utilities-developer-workflows.json) for limits,
intentional differences and the verification checklist.
