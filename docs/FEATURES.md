# Cursory Feature Map

Verified at `ac30241f5aaee8d857e8fef1ec1d244bde188077` · `2026-12-13` · Structural view: `none`

Source state: committed

Premises: Windows 데스크톱 앱이다. 서버는 없으며 UI 문구는 영어로 하드코딩되어 있다. 설정 파일을 쓰는 항목은 `settings-reset`의 저장과 시작 시 복원 경로를 공유한다. 자동 실행은 레지스트리에 저장한다.

Note: 모듈을 추가하거나 import를 바꾸기 전에는 [아키텍처 규칙](ARCHITECTURE.md)을 확인한다.

## How to use this map

1. 화면 위치로 Screen index에서 후보를 찾고 제보에 나온 표현으로 Alias index에서 좁힌다.
2. `(ambiguous)`이면 후보를 모두 확인하거나 어떤 화면에서 발생했는지 묻는다. `→ none`은 해당 기능이 없다는 뜻이다.
3. 화면 문구를 그대로 검색하고 Pitfalls를 읽은 뒤 Code path 순서로 확인한다. 버튼 옆 식별자는 메시지 또는 처리 함수다.
4. 일치하는 항목이 없으면 소스를 검색해 누락된 표현이나 기능을 추가한다.

## Screen index

| Screen / region | Feature IDs |
|---|---|
| 메인 하단과 상단 상태 배지 | `cursor-lock` |
| MODE → App window → TARGET | `window-target` |
| MODE → Monitor → TARGET | `monitor-target` |
| MODE → Custom rect → TARGET | `rect-input` |
| Custom rect → 별도 선택 창 | `rect-draw` |
| SETTINGS → Padding | `padding` |
| SETTINGS → Hotkey 및 전역 키 입력 | `hotkey` |
| SETTINGS → Windows 키 차단 | `windows-key-lock` |
| SETTINGS → 최소화 옵션 | `minimize-active` |
| SETTINGS → 시작 프로그램 | `autostart` |
| SETTINGS → 시작 창 표시 | `start-hidden` |
| 제목 표시줄과 SETTINGS → Close button | `window-close` |
| Windows 알림 영역 → 우클릭 메뉴 | `tray-menu` |
| 트레이 메뉴 → About 창 | `about` |
| 실행 파일 → 기존 프로세스 | `single-instance` |
| SETTINGS 하단과 앱 시작 시점 | `settings-reset` |

## Alias index

| User says | Feature IDs |
|---|---|
| 상태, 가두기, 잠금, 풀림, 자동 해제 | `cursor-lock` |
| 토글 (ambiguous) | `cursor-lock`, `hotkey`, `tray-menu` |
| 창 목록, 대상 창, 창 선택 | `window-target` |
| 내 창 (ambiguous) | `window-target`, `minimize-active` |
| 새로고침 (ambiguous) | `window-target`, `monitor-target` |
| 모니터, 듀얼 화면, 해상도 | `monitor-target` |
| 미리보기 (ambiguous) | `monitor-target`, `hotkey` |
| 사각형, 좌표 (ambiguous) | `rect-input`, `rect-draw` |
| 가로, 세로, 너비, 높이 | `rect-input` |
| 그리기 | `rect-draw` |
| 테두리 (ambiguous) | `rect-draw`, `padding` |
| 드래그 (ambiguous) | `rect-draw`, `window-close` |
| 확정, 취소 (ambiguous) | `rect-draw`, `hotkey` |
| Windows 키, 윈도우 키, 윈키, 시작 메뉴, Win 조합, 차단 | `windows-key-lock` |
| 여백, 패딩, 픽셀 | `padding` |
| 핫키, 단축키, Ctrl+Alt+L, 녹화 | `hotkey` |
| 활성화 시 최소화, 창이 안 내려감 | `minimize-active` |
| 자동 실행, 시작 프로그램, 부팅, 레지스트리 | `autostart` |
| 초기화 (ambiguous) | `settings-reset`, `autostart` |
| 재실행 (ambiguous) | `settings-reset`, `window-target`, `single-instance` |
| 시작 시 숨김 | `start-hidden` |
| 실행해도 창이 안 뜸 (ambiguous) | `start-hidden`, `single-instance` |
| 트레이 (ambiguous) | `start-hidden`, `window-close`, `tray-menu` |
| 닫기 (ambiguous) | `window-close`, `about` |
| 종료 (ambiguous) | `window-close`, `tray-menu` |
| 최소화 | `window-close` |
| 아이콘, 더블클릭 | `tray-menu` |
| 복원 (ambiguous) | `tray-menu`, `single-instance` |
| 정보, 버전, GitHub, X, 링크 | `about` |
| 중복 실행, 두 번째 실행 | `single-instance` |
| 리셋, 설정 저장, 기본값 | `settings-reset` |
| 모니터 번호 직접 입력 | → none, nearest: `monitor-target` |
| 재실행 시 대상 창 자동 재선택 | → none, nearest: `window-target` |

## Features

### `cursor-lock`: 커서 가두기와 해제

- **Where**: 메인 하단과 상단 상태 배지
- **Aliases**: 상태, 가두기, 잠금, 풀림, 자동 해제, 토글 (inferred)
- **UI strings**: "STATUS" (untranslated), "MODE" (untranslated), "TARGET" (untranslated), "SETTINGS" (untranslated), "ACTIVE" (untranslated), "IDLE" (untranslated), "cannot activate: {e}" (untranslated), "activate error: {e}" (untranslated), "auto-released: {reason}" (untranslated), "released" (untranslated)
- **Controls**: "ACTIVATE" (untranslated) → `ToggleActive`, "RELEASE" (untranslated) → `ToggleActive`
- **Code path**:
  - Entry: `src/app/view.rs` → `action_button`, `titlebar`
  - Code: `src/app/update.rs` → `update`, `on_tick`
  - Code: `src/app/logic.rs` → `toggle`, `activate`, `deactivate`
  - Code: `src/confine.rs` → `activate`, `run_loop`, `refresh_clip`, `apply`, `release`, `take_auto_release`
  - Code: `src/app/style.rs` → `status_description`
  - Code: `src/app/mod.rs` → `window_icon`
- **Tests**: none
- **Pitfalls**: 대상 창을 닫으면 자동 해제 → 작업 루프가 NoHandle을 받으면 제한을 풀고 사유를 남긴다, source: `src/confine.rs` → `refresh_clip`
- **Shares**: `src/settings.rs`
- **Related**: `window-target`, `hotkey`, `tray-menu`

### `window-target`: 가둘 창 선택

- **Where**: MODE → App window → TARGET
- **Aliases**: 창 목록, 내 창, 대상 창, 창 선택, 새로고침, 재실행 (inferred)
- **UI strings**: "(this app) Cursory" (untranslated), "no target window selected" (untranslated), "windows refreshed ({} found)" (untranslated)
- **Controls**: "App window" (untranslated) → `ModeSelected`, 창 목록 → `WindowTargetSelected`, "Refresh" (untranslated) → `RefreshWindows`
- **Code path**:
  - Entry: `src/app/view.rs` → `mode_picker`
  - Code: `src/app/panels.rs` → `window_panel`
  - Code: `src/app/update.rs` → `on_mode_selected`, `on_window_target_selected`, `on_refresh_windows`
  - Code: `src/target.rs` → `enumerate`
  - Code: `src/app/logic.rs` → `build_cage_mode`
  - Code: `src/confine.rs` → `read_window_rect`
- **Tests**: none
- **Pitfalls**: 재실행 후 창 선택이 사라짐 → 시작할 때 선택한 창 핸들을 비운다, source: `src/app/mod.rs` → `default`
- **Shares**: `src/settings.rs`
- **Related**: `cursor-lock`, `settings-reset`

### `monitor-target`: 모니터 선택과 화면 구성 갱신

- **Where**: MODE → Monitor → TARGET
- **Aliases**: 모니터, 듀얼 화면, 해상도, 새로고침, 미리보기 (inferred)
- **UI strings**: "No monitors. Try Refresh." (untranslated), "#{}  {}×{} at ({},{}){}" (untranslated), "display changed ({} monitor(s))" (untranslated), "monitors refreshed ({} found)" (untranslated)
- **Controls**: "Monitor" (untranslated) → `ModeSelected`, 모니터 그림 → `MonitorSelectedByIndex`, "Refresh" (untranslated) → `RefreshMonitors`
- **Code path**:
  - Entry: `src/app/panels.rs` → `monitor_panel`
  - Code: `src/app/monitor_preview.rs` → `draw`, `update`, `preview_layout`
  - Code: `src/app/update.rs` → `on_mode_selected`, `on_monitor_selected`, `on_refresh_monitors`, `on_tick`
  - Code: `src/app/logic.rs` → `poll_monitor_changes`, `refresh_controller_mode`, `persist`
  - Code: `src/monitor.rs` → `enumerate`
- **Tests**: none
- **Pitfalls**: 새로고침 뒤 첫 모니터 선택 → 이전 인덱스가 목록 범위를 벗어나면 0으로 바꾼다, source: `src/app/update.rs` → `on_refresh_monitors`
- **Shares**: `src/settings.rs`
- **Related**: `cursor-lock`, `settings-reset`

### `rect-input`: 좌표와 크기 입력

- **Where**: MODE → Custom rect → TARGET
- **Aliases**: 사각형, 좌표, 가로, 세로, 너비, 높이 (inferred)
- **UI strings**: "left not a number" (untranslated), "top not a number" (untranslated), "width not a number" (untranslated), "height not a number" (untranslated), "width/height must be positive" (untranslated)
- **Controls**: "Custom rect" (untranslated) → `ModeSelected`, "Left" (untranslated) → `FieldChanged`, "Top" (untranslated) → `FieldChanged`, "Width" (untranslated) → `FieldChanged`, "Height" (untranslated) → `FieldChanged`
- **Code path**:
  - Entry: `src/app/panels.rs` → `custom_panel`
  - Code: `src/app/update.rs` → `on_field_changed`
  - Code: `src/app/custom_rect.rs` → `set`, `parse`
  - Code: `src/app/logic.rs` → `build_cage_mode`, `persist`
- **Tests**: none
- **Pitfalls**: 너비나 높이가 0이면 활성화 실패 → 두 값 모두 양수여야 한다, source: `src/app/custom_rect.rs` → `parse`
- **Shares**: `src/settings.rs`
- **Related**: `rect-draw`, `settings-reset`

### `rect-draw`: 화면에서 사각형 이동과 크기 조절

- **Where**: Custom rect → 별도 선택 창
- **Aliases**: 사각형, 좌표, 그리기, 테두리, 드래그, 확정, 취소 (inferred)
- **UI strings**: "draw cancelled" (untranslated), "rect set: {}×{} at ({},{})" (untranslated), "failed to read rect window position" (untranslated)
- **Controls**: "Draw on screen" (untranslated) → `StartDrawRect`, 가운데 → `RectWindowDrag`, 모서리 → `RectWindowResize`, "Confirm" (untranslated) → `ConfirmRect`, "×" (untranslated) → `CancelRect`, Enter 키 → `ConfirmRect`, Esc 키 → `CancelRect`
- **Code path**:
  - Entry: `src/app/panels.rs` → `custom_panel`
  - Code: `src/app/draw.rs` → `view`, `resize_zone`
  - Code: `src/app/mod.rs` → `subscription`
  - Code: `src/app/update_draw.rs` → `on_start_draw_rect`, `on_rect_window_drag`, `on_rect_window_resize`, `on_confirm_rect`, `on_cancel_rect`, `on_rect_geometry_fetched`
  - Code: `src/app/draw_session.rs` → `begin`, `end`
  - Code: `src/app/logic.rs` → `persist`, `exit_draw_mode`
- **Tests**: none
- **Pitfalls**: 확정해도 좌표가 그대로임 → 창 위치를 읽지 못하면 변경을 저장하지 않는다, source: `src/app/update_draw.rs` → `on_rect_geometry_fetched`
- **Shares**: `src/settings.rs`
- **Related**: `rect-input`, `settings-reset`

### `padding`: 커서 영역 안쪽 여백 조절

- **Where**: SETTINGS → Padding
- **Aliases**: 여백, 패딩, 테두리, 픽셀 (inferred)
- **UI strings**: "px" (untranslated), "padding not a number" (untranslated), "padding error: {e}" (untranslated)
- **Controls**: "Padding" (untranslated) → `FieldChanged`
- **Code path**:
  - Entry: `src/app/settings_view.rs` → `padding_row`
  - Code: `src/app/update.rs` → `on_field_changed`
  - Code: `src/app/logic.rs` → `parse_padding`, `refresh_padding`, `persist`
  - Code: `src/confine.rs` → `set_padding`, `resolve_rect`, `inset`
- **Tests**: none
- **Pitfalls**: 여백을 지우면 0 적용 → 빈 문자열을 0으로 해석한다, source: `src/app/logic.rs` → `parse_padding`
- **Shares**: `src/settings.rs`
- **Related**: `cursor-lock`, `settings-reset`

### `hotkey`: 전역 단축키 녹화와 토글

- **Where**: SETTINGS → Hotkey 및 전역 키 입력
- **Aliases**: 핫키, 단축키, Ctrl+Alt+L, 녹화, 미리보기, 확정, 취소, 토글 (inferred)
- **UI strings**: "Hotkey unavailable" (untranslated), "Hotkey  {}" (untranslated), "Recording  press a combo..." (untranslated), "Recording  {mods_str}+_" (untranslated), "Preview  {}" (untranslated), "hotkey unchanged" (untranslated), "{e} — try another combo" (untranslated)
- **Controls**: "Change" (untranslated) → `StartHotkeyRecord`, 키 입력 → `KeyCaptured`, "Confirm" (untranslated) → `ConfirmHotkeyRecord`, "Cancel" (untranslated) → `CancelHotkeyRecord`, Esc 키 → `on_key_captured`
- **Code path**:
  - Entry: `src/app/settings_view.rs` → `hotkey_row`, `hotkey_label`
  - Code: `src/app/mod.rs` → `default`, `subscription`
  - Code: `src/app/update_hotkey.rs` → `on_start_hotkey_record`, `on_key_captured`, `on_confirm_hotkey_record`, `on_cancel_hotkey_record`
  - Code: `src/app/hotkey_recorder.rs` → `set_combo`, `pending`
  - Code: `src/app/key_input.rs` → `from_iced`, `describe_modifiers`
  - Code: `src/hotkey.rs` → `try_new`, `rebind`, `poll_toggle`, `serialize`
  - Code: `src/app/update.rs` → `on_tick`
  - Code: `src/app/logic.rs` → `persist`, `toggle`
- **Tests**: `src/app/key_input.rs` → `representative_keys_map_through_debug_names`, `reserved_keys_are_rejected`, `unidentified_physical_is_rejected`
- **Pitfalls**: 확정 버튼 비활성화 → 녹화한 조합이 있어야 버튼에 이벤트를 연결한다, source: `src/app/settings_view.rs` → `hotkey_row`
- **Shares**: `src/settings.rs`
- **Related**: `cursor-lock`, `settings-reset`

### `windows-key-lock`: 커서를 가둔 동안 양쪽 Windows 키 차단

- **Where**: SETTINGS → 최소화 옵션 아래
- **Aliases**: Windows 키, 윈도우 키, 윈키, 시작 메뉴, Win 조합, 차단 (inferred)
- **UI strings**: "Choose a toggle hotkey without Win first" (untranslated), "Turn off Windows key blocking or choose a hotkey without Win" (untranslated)
- **Controls**: "Block Windows keys while active" (untranslated) → `BlockWindowsKeyToggled`
- **Code path**:
  - UI: `src/app/settings_view.rs` → `settings_panel`
  - State: `src/app/update.rs` → `on_block_windows_key_toggled`, `on_tick`
  - State: `src/app/update_hotkey.rs` → `on_confirm_hotkey_record`
  - State: `src/app/logic.rs` → `activate`, `deactivate`, `apply_defaults`, `persist`
  - Code: `src/confine.rs` → `set_windows_key_lock`, `refresh_clip`, `take_auto_release`
  - Code: `src/windows_key.rs` → `install`, `filter`, `should_block`, `suspend`, `drop`
  - Data: `src/settings.rs` → `parse`, `serialize` · `block_windows_key` 기본값은 false
- **Tests**: `src/windows_key.rs` → `filters_only_windows_key_presses_while_enabled`, `src/confine.rs` → `windows_key_lock_follows_cursor_lifetime`, `src/hotkey.rs` → `detects_recorded_and_registered_windows_shortcuts`, `src/settings.rs` → `windows_key_lock_is_opt_in`, `windows_key_lock_round_trips_without_changing_other_options`
- **Pitfalls**: 차단을 켤 수 없음 → 토글 단축키가 Win 조합이면 해제 수단을 보호하기 위해 거부한다, source: `src/app/update.rs` → `on_block_windows_key_toggled`
- **Shares**: `src/hotkey.rs` → `uses_windows_key`
- **Related**: `cursor-lock`, `hotkey`, `settings-reset`

### `minimize-active`: 활성화할 때 메인 창 최소화

- **Where**: SETTINGS → 최소화 옵션
- **Aliases**: 활성화 시 최소화, 내 창, 창이 안 내려감 (inferred)
- **UI strings**: "Minimize this window on activate" (untranslated)
- **Controls**: "Minimize this window on activate" (untranslated) → `MinimizeOnActivateToggled`
- **Code path**:
  - Entry: `src/app/settings_view.rs` → `settings_panel`
  - Code: `src/app/update.rs` → `on_minimize_on_activate_toggled`
  - Code: `src/app/logic.rs` → `persist`, `activate`, `deactivate`
- **Tests**: none
- **Pitfalls**: 내 창이 안 내려감 → Cursory 자체가 대상이면 최소화를 건너뛴다, source: `src/app/logic.rs` → `activate`
- **Shares**: `src/settings.rs`
- **Related**: `cursor-lock`, `window-target`, `settings-reset`

### `autostart`: Windows 로그인 시 자동 실행

- **Where**: SETTINGS → 시작 프로그램
- **Aliases**: 자동 실행, 시작 프로그램, 부팅, 레지스트리, 초기화 (inferred)
- **UI strings**: "launch on startup enabled" (untranslated), "launch on startup disabled" (untranslated), "startup setting failed: {e}" (untranslated)
- **Controls**: "Launch on Windows startup" (untranslated) → `LaunchOnStartupToggled`
- **Code path**:
  - Entry: `src/app/settings_view.rs` → `settings_panel`
  - Code: `src/app/update.rs` → `on_launch_on_startup_toggled`
  - Data: `src/autostart.rs` → `set_enabled`, `write_value`, `delete_value`, `is_enabled`
  - Code: `src/app/mod.rs` → `default`
  - Data: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`의 `Cursory` 값
- **Tests**: none
- **Pitfalls**: 초기화 후 자동 실행 유지 → 기본값 복원은 Run 키를 변경하지 않는다, source: `src/app/logic.rs` → `apply_defaults`
- **Shares**: `src/app/mod.rs`
- **Related**: `start-hidden`, `settings-reset`

### `start-hidden`: 처음 실행할 때 트레이로 숨기기

- **Where**: SETTINGS → 시작 창 표시
- **Aliases**: 시작 시 숨김, 실행해도 창이 안 뜸, 트레이 (inferred)
- **UI strings**: "Start hidden in tray" (untranslated)
- **Controls**: "Start hidden in tray" (untranslated) → `StartInTrayToggled`
- **Code path**:
  - Entry: `src/app/settings_view.rs` → `settings_panel`
  - Code: `src/app/update.rs` → `on_start_in_tray_toggled`, `on_window_opened`
  - Code: `src/app/logic.rs` → `persist`, `hide_to_tray`
  - Code: `src/app/mod.rs` → `default`, `boot`
- **Tests**: none
- **Pitfalls**: 옵션을 켜도 바로 숨지 않음 → 처음 창을 열 때 적용한다, source: `src/app/update.rs` → `on_window_opened`
- **Shares**: `src/settings.rs`
- **Related**: `tray-menu`, `settings-reset`

### `window-close`: 창 이동과 닫기 동작 선택

- **Where**: 제목 표시줄과 SETTINGS → Close button
- **Aliases**: 닫기, 종료, 최소화, 드래그, 트레이 (inferred)
- **UI strings**: "Close button" (untranslated), "tray unavailable — minimized" (untranslated)
- **Controls**: "Send to tray" (untranslated) → `CloseBehaviorSelected`, "Exit app" (untranslated) → `CloseBehaviorSelected`, 제목 표시줄 → `DragWindow`, 최소화 → `MinimizeApp`, 닫기 → `CloseApp`
- **Code path**:
  - Entry: `src/app/view.rs` → `titlebar`
  - Code: `src/app/settings_view.rs` → `close_behavior_section`
  - Code: `src/app/update.rs` → `on_drag_window`, `on_close_behavior_selected`, `on_close_requested`, `on_minimize_state_checked`
  - Code: `src/app/logic.rs` → `persist`, `close_app`, `hide_to_tray`, `exit_app`
  - Code: `src/app/tray_state.rs` → `mark_hidden`
- **Tests**: none
- **Pitfalls**: 트레이 대신 최소화 → 트레이 서비스가 없으면 창을 최소화한다, source: `src/app/logic.rs` → `hide_to_tray`
- **Shares**: `src/settings.rs`
- **Related**: `tray-menu`, `settings-reset`

### `tray-menu`: 트레이에서 복원하고 제한을 전환하거나 종료

- **Where**: Windows 알림 영역 → 우클릭 메뉴
- **Aliases**: 트레이, 아이콘, 복원, 종료, 토글, 더블클릭 (inferred)
- **UI strings**: "hidden to tray — double-click tray icon to restore" (untranslated), "restored" (untranslated)
- **Controls**: "Show Cursory" (untranslated) → `Restore`, 아이콘 더블클릭 → `Restore`, "Activate confine" (untranslated) → `Toggle`, "Release confine" (untranslated) → `Toggle`, "About Cursory" (untranslated) → `About`, "Exit" (untranslated) → `Exit`
- **Code path**:
  - Entry: `src/tray.rs` → `tray_wnd_proc`, `show_context_menu`, `poll`, `update_icon`
  - Code: `src/app/update.rs` → `on_tick`
  - Code: `src/app/logic.rs` → `restore_from_tray`, `toggle`, `open_about`, `exit_app`
  - Code: `src/app/tray_state.rs` → `mark_restored`
- **Tests**: none
- **Pitfalls**: 아이콘 한 번 클릭으로 복원되지 않음 → 왼쪽 더블클릭에 복원 이벤트를 보낸다, source: `src/tray.rs` → `tray_wnd_proc`
- **Shares**: `src/tray.rs`
- **Related**: `window-close`, `cursor-lock`, `about`

### `about`: 버전 확인과 외부 링크 열기

- **Where**: 트레이 메뉴 → About 창
- **Aliases**: 정보, 버전, GitHub, X, 링크, 닫기 (inferred)
- **UI strings**: "About Cursory" (untranslated), "Cursory" (untranslated)
- **Controls**: "About Cursory" (untranslated) → `About`, GitHub 아이콘 → `OpenUrl`, X 아이콘 → `OpenUrl`, "Close" (untranslated) → `CloseAbout`
- **Code path**:
  - Entry: `src/tray.rs` → `show_context_menu`
  - Code: `src/app/update.rs` → `on_tick`, `update`, `on_close_requested`
  - Code: `src/app/logic.rs` → `open_about`, `close_about`
  - Code: `src/app/about.rs` → `view`, `icon_link`
  - Code: `src/browser.rs` → `open`
- **Tests**: none
- **Pitfalls**: none
- **Shares**: `src/tray.rs`
- **Related**: `tray-menu`

### `single-instance`: 다시 실행해 기존 창 복원

- **Where**: 실행 파일 → 기존 프로세스
- **Aliases**: 중복 실행, 두 번째 실행, 복원, 실행해도 창이 안 뜸, 재실행 (inferred)
- **UI strings**: "restored" (untranslated)
- **Controls**: 실행 파일 재실행 → `main`
- **Code path**:
  - Entry: `src/main.rs` → `main`
  - Code: `src/single_instance.rs` → `acquire`, `signal_existing`, `poll_show_request`
  - Code: `src/app/update.rs` → `on_tick`
  - Code: `src/app/logic.rs` → `restore_from_tray`
- **Tests**: none
- **Pitfalls**: 두 번째 창이 안 뜸 → 기존 인스턴스에 신호를 보내고 새 프로세스는 종료한다, source: `src/main.rs` → `main`
- **Shares**: `src/app/logic.rs`
- **Related**: `tray-menu`, `start-hidden`

### `settings-reset`: 설정 저장과 복원 및 초기화

- **Where**: SETTINGS 하단과 앱 시작 시점
- **Aliases**: 초기화, 리셋, 설정 저장, 재실행, 기본값 (inferred)
- **UI strings**: "click Reset again to confirm" (untranslated), "settings reset to defaults" (untranslated)
- **Controls**: "Reset to defaults" (untranslated) → `ResetSettings`, "Click again to confirm reset" (untranslated) → `ResetSettings`
- **Code path**:
  - Entry: `src/app/settings_view.rs` → `reset_row`
  - Code: `src/app/update.rs` → `on_reset_settings`
  - Code: `src/app/logic.rs` → `apply_defaults`, `persist`
  - Code: `src/hotkey.rs` → `reset_default`
  - Data: `src/settings.rs` → `default`, `save`, `config_path`, `load` · `%APPDATA%\cursory\settings.conf`
  - Code: `src/app/mod.rs` → `boot`, `default`
- **Tests**: none
- **Pitfalls**: 재실행 후 기본값으로 돌아감 → 설정 경로나 파일을 읽지 못하면 기본값을 반환한다, source: `src/settings.rs` → `load`
- **Shares**: `src/settings.rs`
- **Related**: `autostart`, `hotkey`
