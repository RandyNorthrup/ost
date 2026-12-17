# Changelog fragments

A change worth a line in [CHANGELOG.md](../CHANGELOG.md) brings that line
here, as a file of its own, instead of editing the changelog's Unreleased
section. Every pull request used to add its line at the same spot, which
made it the biggest source of merge conflicts. A release puts the
fragments together into its section of the changelog and deletes them
([releasing](../docs/releasing.md)).

## A fragment

`changelog.d/<id>.<section>.md`:

- `<id>` is the pull request's number (`712`) or the task's id
  (`TASK-0827`): letters, digits and `-`. Two fragments for the same id
  differ by section, or add a word (`TASK-0827-hold.fixed.md`).
- `<section>` is one of Keep a Changelog's sections: `added`, `changed`,
  `deprecated`, `removed`, `fixed` or `security`.

The file holds the entry as the changelog writes it: a Markdown list item
starting with `- `, its further lines indented two spaces, wrapped at 76
columns, in the user's words, ending with the task or pull request it came
from. Several items make several entries. For example,
`changelog.d/TASK-0827.fixed.md`:

```markdown
- Calls: a meeting put on hold for another call keeps its video quality
  when you go back to it (TASK-0827).
```

No headings: the file name gives the section.

## Checks

CI checks every pull request into `main`
(`sh tools/lint/lint.sh changelog`, which `just lint` runs too):

- every file here (but this one) is a fragment as above;
- the pull request adds no entry to CHANGELOG.md's Unreleased section: it
  fails with "adds … to CHANGELOG.md's Unreleased section … Add a fragment
  instead". Edits to released sections (a backport's note, a typo) are
  fine;
- a pull request that changes the version (the release's) has assembled
  the fragments.

`python3 tools/ci/changelog.py preview` prints the section the fragments
would make now.
