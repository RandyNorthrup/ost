# QML unit tests

The QML components' own behaviour (keys, focus, bindings, what a control
draws) is tested with [Qt Quick Test](https://doc.qt.io/qt-6/qtquicktest-index.html):
a `tst_*.qml` file holds one or more `TestCase` items, and Qt's
`qmltestrunner` runs every `test_` function in it with real key and mouse
events. They sit next to the Node tests in `desktop/tests`; the first,
[tst_list_keys.qml](../../desktop/tests/tst_list_keys.qml), tests
`ListKeys.qml`, the list keyboard of Activity, @mentions, Drafts and the
quick views.

These are not the test harness's `--…-test` runs
([docs/desktop.md](../desktop.md#test-harness)), which drive the whole
signed-in app; a QML unit test loads one component on its own, with no
backend, account or network.

## In CI

The **Lint (QML, C++, JavaScript, shell, Python)** job of
[ci.yml](../../.github/workflows/ci.yml) runs
[tools/ci/qml-tests.sh](../../tools/ci/qml-tests.sh) after qmllint, on every
push to `main` and every pull request that changes anything but the
backlog, docs or Markdown (the "Changed files" job's `code` flag,
[tools/ci/ci_paths.py](../../tools/ci/ci_paths.py)). It uses the job's Ubuntu
26.04 Qt, the one the app builds with, and its QtTest QML module
(`qml6-module-qttest`: the build dependencies already bring it in, and the
job names it so it doesn't rely on that). The script:

- finds every `tst_*.qml` in the repository (`target/`, `vendor/`, `.git`
  and `node_modules` aside), so a test anywhere runs without being listed;
- writes `desktop/qml/qmldir` (git ignores it), the one qmllint uses, so that
  `EmojiNames`, `IconCache`, `Mri` and `Presence` are singletons in the tests
  as they are in the app;
- runs each file on its own, offscreen (`QT_QPA_PLATFORM=offscreen`) with
  Qt Quick's software renderer (`QT_QUICK_BACKEND=software`: runners have
  no display or GPU), with a two-minute limit;
- puts a stand-in in `FluentIcon.qml`'s place, an Item with the same
  properties and no picture: the app's own picture provider isn't there, and
  each icon warned about it;
- keeps the run's QML disk cache and the tests' temporary folder (`TMPDIR`)
  in one folder that it removes at the end;
- fails when a test fails, when a file doesn't load, when a file runs no
  test function (no `test_` functions, or a `when:` that never comes true),
  when a test skips (in CI a skip is a test that never runs), when its
  output has a "Binding loop detected" anywhere (Qt's own limit of 2000
  printed warnings a file is off for that), and when no `tst_*.qml` exists
  at all, so the step can't pass by testing nothing.

On its first pull request (#509) the step took 0.1 s and the job's install
and run times were unchanged, in a job that ends about 20 minutes before
the slowest one, so it adds nothing to CI's wall time.

## Writing one

- Name it `tst_<what>.qml` and put it in `desktop/tests`. Import the app's
  QML folder as a namespace (`import "../qml" as Ost`) and use the
  component as `Ost.ListKeys { … }`.
- Wire the component up the way the app does (the same parent, the same
  signal handlers), and drive it with `keyClick`, `mouseClick` and the
  other [TestCase](https://doc.qt.io/qt-6/qml-qttest-testcase.html)
  functions rather than calling its internals.
- QML can't remove a file: a test that writes one writes it into
  `StandardPaths.writableLocation(StandardPaths.TempLocation)`
  (`import QtCore`), which is the folder above, never into `/tmp`.
- What the component reads from the window around it (`theme`, `backend`)
  must be given in the test file. For the theme, make the app's own
  (`Ost.Theme { id: theme }`). For a Rust backend, `import com.ost.desktop`
  and make its stand-in under the name the component reads
  (`ChatBackend { id: chatBackend }`; TASK-0818). The script makes that
  module from desktop/src's bridges on every run
  (`tools/lint/backend_qmltypes.py --mocks`), so each stand-in has exactly
  the real type's properties, signals and methods, with the same names and
  types. A component calling a member the backend doesn't have fails, as it
  would in the app. A test sets the stand-in's properties, emits its
  signals, chooses what a method gives back (`mockReturns`: a value, or a
  function of the arguments) and checks the calls made (`mockCalls`:
  `[name, args…]` each). [tst_backend_mocks.qml](../../desktop/tests/tst_backend_mocks.qml)
  shows each.
- Call `failOnWarning(/.?/)` in `init()` so a warning (a binding's
  TypeError, an undefined property) fails the test instead of scrolling
  past.
- Reset the state each test changes in `init()`; Qt runs the `test_`
  functions in name order.
- A test of the local day (a date's name, a time at midnight UTC) can't
  fail in CI, which runs in UTC. Give the file a zone of its own with a
  line of its own, `// qml-test-tz: PST8PDT,M3.2.0,M11.1.0`; the script
  runs that file with `TZ` set to it. A POSIX rule like that one needs no
  tzdata in the runner. Check the zone took in the test too
  (`getTimezoneOffset()`), so a runner that ignored it can't pass it
  (TASK-1160, [tst_meeting_dates_local_day.qml](../../desktop/tests/tst_meeting_dates_local_day.qml)).
- Check that it fails without the behaviour it tests: break the component
  (one line at a time) and run it.

## Running them locally

```bash
sh tools/ci/qml-tests.sh                                # every tst_*.qml, as CI does
sh tools/ci/qml-tests.sh desktop/tests/tst_list_keys.qml  # one file
```

It needs Qt's `qmltestrunner` and the QtTest QML module: on Debian and
Ubuntu `qt6-declarative-dev-tools` (a build dependency already) and
`qml6-module-qttest`; on Arch both come with `qt6-declarative`. Set
`QMLTESTRUNNER` to use another one. While you work on one test, run
qmltestrunner yourself with the TestCase's name and the function's
(`QT_QPA_PLATFORM=offscreen /usr/lib/qt6/bin/qmltestrunner -input desktop/tests/tst_list_keys.qml ListKeys::test_home_and_end_jump_and_scroll`);
a bare function name matches nothing and runs no test.
