# Cursory Architecture Rules

Verified at `ac30241` · `2026-12-13` · Structural view: `none` · Feature map: [docs/FEATURES.md](FEATURES.md)

Premises: `Cargo.toml`은 Windows용 Rust 2024 바이너리 하나를 정의한다. `build.rs`는 빌드 시 아이콘을 포함한다. 아래 규칙은 `src/`의 Rust 코드에 적용한다.

## How to use these rules

1. 기능 변경은 [기능 지도](FEATURES.md)에서 시작한다. 파일을 새 위치에 두거나 모듈과 import를 추가하기 전에 Units에서 양쪽 역할을 찾는다.
2. MUST 위반은 결함이다. SHOULD에서 벗어나면 PR에 이유를 남긴다.
3. Known violations에 적힌 코드를 새 구현의 선례로 삼지 않는다.

## Units

May depend on은 현재 사용하는 내부 의존 방향이다. 새 연결은 Rules에 따라 판단한다. `app` 하위 모듈은 한 단위로 묶었다.

| Unit | Path | Responsibility | May depend on |
|---|---|---|---|
| main | `src/main.rs` | 중복 실행을 처리하고 iced 데몬을 시작한다. | single_instance, app |
| app | `src/app/` | 화면을 그리고 메시지를 받아 기능 모듈을 호출한다. | windows_key를 제외한 아래 11개 모듈 |
| domain | `src/domain.rs` | 모드와 닫기 동작의 공통 타입을 정의한다. | none |
| settings | `src/settings.rs` | 설정 파일을 읽고 쓴다. | domain |
| confine | `src/confine.rs` | 화면 좌표를 계산하고 커서 제한을 유지하거나 해제한다. | windows_key |
| monitor | `src/monitor.rs` | 모니터와 화면 영역을 열거한다. | confine |
| windows_key | `src/windows_key.rs` | 커서 제한 중 양쪽 Windows 키 입력을 차단하고 해제한다. | none |
| target | `src/target.rs` | 선택 가능한 창을 열거한다. | none |
| hotkey | `src/hotkey.rs` | 전역 단축키를 등록하고 토글 이벤트를 읽는다. | none |
| tray | `src/tray.rs` | 트레이 아이콘과 메뉴 이벤트를 관리한다. | icon |
| icon | `src/icon.rs` | 아이콘 상태와 RGBA 데이터을 만든다. | none |
| single_instance | `src/single_instance.rs` | 중복 실행을 감지하고 기존 창에 복원 요청을 보낸다. | none |
| autostart | `src/autostart.rs` | Windows 시작 프로그램 등록을 관리한다. | none |
| browser | `src/browser.rs` | 외부 링크를 연다. | none |

`rg 'crate::|super::' src`와 `src/main.rs`의 직접 호출을 대조했다. 단위 간 순환은 없다. 아래 검색은 저장소 루트에서 실행한다. 일치 항목이 없으면 `rg`는 1을 반환한다.

## Rules

### `arch-iced-ui-only`

- **Level**: MUST
- **Rule**: 테스트를 포함해 `iced`를 직접 사용하는 코드는 `src/main.rs` 또는 `src/app/`에 둔다.
- **Why**: Decisions에서 키 입력 변환과 화면 표현을 UI 쪽으로 모으기로 했다.
- **Evidence**: 두 경로 밖의 12개 파일 중 위반은 0개다. · `rg -l '\biced\b' src -g '*.rs' -g '!src/main.rs' -g '!src/app/**'`
- **Exceptions**: none
- **Enforced by**: draft: ripgrep · review

### `arch-no-app-back-import`

- **Level**: MUST
- **Rule**: `app` 밖에서 `app`을 참조할 수 있는 파일은 `src/main.rs`뿐이다.
- **Why**: `app`이 기능 모듈을 조합한다. `src/domain.rs`는 설정 모듈에서 앱으로 되돌아가는 의존을 제거한 이유를 명시한다.
- **Evidence**: 기능 모듈 12개에서 역방향 참조 0건. · `rg -l '\b(crate|super)::app\b' src -g '*.rs' -g '!src/main.rs' -g '!src/app/**'`
- **Exceptions**: none
- **Enforced by**: draft: ripgrep · review

### `arch-domain-leaf`

- **Level**: MUST
- **Rule**: `src/domain.rs`에서 다른 프로젝트 모듈을 참조하지 않는다.
- **Why**: `app`과 `settings`가 함께 쓰는 `Mode`와 `CloseBehavior`를 양쪽에 의존하지 않는 곳에 둬야 순환을 피할 수 있다.
- **Evidence**: 공통 enum 2개, 사용 모듈 2개, 내부 참조 0건. · `rg '^(pub )?use crate::domain|^pub enum (Mode|CloseBehavior)' src` · `rg -n '\b(crate|super)::' src/domain.rs`
- **Exceptions**: none
- **Enforced by**: draft: ripgrep · review

### `arch-win32-outside-app`

- **Level**: SHOULD
- **Rule**: Win32 호출과 관련 unsafe 코드는 `app`과 `main` 밖의 기능 모듈에 둔다.
- **Why**: 창, 트레이, 커서 등을 다루는 모듈이 Windows API를 직접 호출하고 앱은 그 결과를 사용한다.
- **Evidence**: 일치한 8개 파일 모두 기능 모듈이다. · `rg -l 'windows::Win32|\bunsafe\b' src`
- **Exceptions**: none
- **Enforced by**: review

### `arch-settings-file-access`

- **Level**: SHOULD
- **Rule**: 설정 파일 경로 결정과 파일 입출력은 `src/settings.rs`에 둔다.
- **Why**: 앱은 시작할 때 `load`로 읽고 `persist`에서 `save`를 호출한다. 시작 프로그램 등록은 별도로 레지스트리를 쓴다.
- **Evidence**: 30개 파일 중 1개만 일치한다. · `rg -l 'std::fs|\bfs::|APPDATA' src`
- **Exceptions**: none
- **Enforced by**: review

### `arch-app-impl-location`

- **Level**: SHOULD
- **Rule**: `impl App` 블록은 `src/app/`에 둔다.
- **Why**: 화면과 메시지 처리를 여러 파일에 나눠도 앱 상태의 구현은 같은 모듈에 모여 있다.
- **Evidence**: 8개 파일 모두 해당한다. · `rg -l '^impl App ' src`
- **Exceptions**: none
- **Enforced by**: review

### `arch-module-names`

- **Level**: SHOULD
- **Rule**: Rust 모듈 파일명은 snake_case로 쓴다.
- **Why**: 루트와 앱 하위 모듈의 선언과 파일명이 같은 표기법을 따른다.
- **Evidence**: 모듈 선언 13개와 16개, 파일 30개 중 표기 불일치 0개. · `rg -c '^mod [a-z][a-z0-9_]*;' src/main.rs src/app/mod.rs` · `rg --files src -g '*.rs' | wc -l` · `rg --files src -g '*.rs' | rg -v '/[a-z][a-z0-9_]*\.rs$'`
- **Exceptions**: none
- **Enforced by**: review

## Known violations

없음

## Decisions

| Date | Question | Answer |
|---|---|---|
| 2026-12-13 | 기능 모듈에서도 iced를 허용할까? | 사용자 결정에 따라 main과 app에서만 허용한다. 기존 세 파일의 iced 사용도 app으로 옮겼다. |
