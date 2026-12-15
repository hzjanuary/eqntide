# Tasks

## 1. Windows NSIS Finish Page Default

- [x] 1.1 Add `!define MUI_FINISHPAGE_RUN_NOTCHECKED` immediately before `!insertmacro MUI_PAGE_FINISH` in `scripts/packaging/installer.nsi` (preserving `MUI_FINISHPAGE_RUN`, `MUI_FINISHPAGE_RUN_TEXT`, `MUI_FINISHPAGE_RUN_FUNCTION LaunchDesktopAsUser`, and `/S /RESTART` handling), and verify the script compiles with zero warnings via `python3 -m unittest tests.python.test_native_integration`.
- [x] 1.2 Add regression assertions in `tests/python/test_native_integration.py` verifying `!define MUI_FINISHPAGE_RUN_NOTCHECKED` is present and appears before `!insertmacro MUI_PAGE_FINISH`, then verify `python3 -m unittest tests.python.test_native_integration` passes completely.
