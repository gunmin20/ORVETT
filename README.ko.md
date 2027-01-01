# 오브벳 엔진 (Orvett Engine)

[English](README.md) · [개발 현황](docs/PROJECT_STATUS.md) · [로드맵](docs/ROADMAP.md)

오브벳은 Rust로 개발하는 경량 모듈형 게임 엔진입니다. 사람과 AI 에이전트가 같은 API로 게임을 만들고 실행 상태를 살펴보며 테스트할 수 있도록 설계합니다. 인터넷 연결, 사용 정보 전송, 유료 구독이나 AI 서비스 없이도 게임과 시뮬레이션을 실행할 수 있어야 합니다.

## 0.2.5 · 1단계 · 미출시

### 레벨 만들기

[에셋 캐시](docs/ASSETS.md)로 [다층 타일맵](docs/TILEMAP.md)을 읽고 고유 오브젝트 ID를 유지하는 [장면](docs/SCENE.md)을 전환하세요. 장치 없이 [WAV 믹싱](docs/AUDIO.md)을 시험할 수 있습니다. 메도우에서 `render`와 `audio`를 함께 켜면 ffplay를 통한 실험적 실시간 효과음 출력을 시도합니다. 컬링과 충돌 처리 비용은 [측정 기록](docs/OPTIMIZATION.md)을 참고하세요.

```sh
cargo run -p orvett --example asset_loading
cargo run -p orvett --example scene_roundtrip
cargo run -p orvett --features render --example tilemap_layers
cargo run -p orvett --features render --example scene_switching
cargo run -p orvett --features audio --example audio_offline -- effects.wav
```

### 오브벳 메도우

![오브벳 메도우의 시작 지점](docs/images/meadow.png)

보석 12개를 모아 북동쪽 출구로 이동하세요. WASD 또는 방향키로 이동하고 Shift로 달리며 휠로 확대·축소합니다. P는 일시정지, R은 재시작, ESC는 종료입니다. 첫 명령은 게임 창을 열고 두 번째 명령은 화면과 GPU 없이 키 입력으로 게임을 끝까지 진행합니다.

```sh
cargo run -p orvett --features render --example meadow
cargo run -p orvett --features render --example meadow -- --scripted
```

[맵 편집 및 자동 플레이](docs/GAMEPLAY.md) · [직접 제작한 픽셀 아트](docs/ASSETS.md)

### 다른 2D 예제

이동 충돌과 트리거는 [2D 충돌 문서](docs/COLLISION.md)를 참고하세요.

`cargo run -p orvett --features render --example animated_character`로 [고정 틱 애니메이션](docs/ANIMATION.md)을 실행하세요.

택배 로봇을 WASD 또는 방향키로 이동해 보세요. 휠로 확대·축소하고 R로 초기화하며 ESC로 종료합니다. 커서가 창 밖으로 나가도 아직 처리하지 않은 휠 입력은 유지됩니다. 예제는 픽셀 그림을 직접 생성하며 게임에서 사용하는 ECS, 입력, 렌더링 API로 동작합니다.

```sh
cargo run -p orvett --features render --example sprite_playground
cargo run -p orvett --features render --example sprite_playground -- --offscreen courier.png 1920 1080
```

![다리 옆의 택배 로봇](docs/images/sprite_playground.png)

[스프라이트 예제](docs/SPRITES.md), [입력 주입](docs/INPUT.md), [카메라와 텍스처](docs/RENDERING.md) 문서에서 실행과 수정 방법을 확인하세요. Linux 렌더링에는 Vulkan이 필요하며 오프스크린 캡처에도 어댑터가 필요합니다.

기본 실행 방식은 헤드리스 시뮬레이션이며 데스크톱 창 기능을 선택적으로 켤 수 있습니다. 세대 번호를 사용하는 자체 ECS, 타입별 리소스, 등록 순서대로 실행되는 시스템, 플러그인, 수동 프레임 진행, 처리 횟수가 제한된 고정 업데이트, 구조화된 생명주기 로그를 구현했습니다. 공개 API는 실험 단계입니다. 물리, 네트워크, 절차적 생성, 에디터와 AI 기반 상태 검사 도구는 향후 계획입니다.

게임은 `orvett`의 공개 API를 사용합니다. `orvett-app`은 시스템 실행 순서를 관리하고 `orvett-core`의 시계와 `orvett-ecs`의 월드를 소유합니다. 자세한 내용은 [아키텍처 문서](docs/ARCHITECTURE.md)를 참고하세요.

## 설치와 실행

Git과 [rustup](https://rustup.rs/)을 설치하세요. 저장소의 도구 설정 파일이 stable Rust와 rustfmt, Clippy를 선택합니다. 기본 빌드에서는 winit을 컴파일하지 않습니다. 새 환경에서는 선택적 의존성 메타데이터 확인을 위해 Cargo가 레지스트리에 접속할 수 있습니다. [오프라인 준비 방법](docs/DEVELOPMENT.md)을 참고하세요.

```sh
git clone https://github.com/gunmin20/orvett.git
cd orvett
cargo build --workspace
cargo test --workspace
cargo run -p hello_orvett
cargo run -p headless
cargo run -p diagnostics
```

기반 구현이 포함된 체크아웃에서 실행하세요. 첫 번째 예제는 3번째 프레임에서 종료됩니다. 두 번째는 500틱 후 이동 거리가 1,500인지 검증합니다. 세 예제 모두 화면이 필요 없습니다.

## 선택적 GPU 렌더링

GPU 렌더링을 사용하려면 `cargo run -p orvett --features render --example clear_color`를 실행하세요. 명령 끝에 `-- --offscreen frame.png`를 붙이면 창 없이 이미지를 저장합니다. 두 방식 모두 호환 어댑터가 필요합니다. 기본 빌드에는 wgpu와 winit이 포함되지 않습니다.
`--example triangle`을 사용하면 WGSL 셰이더가 세 꼭짓점의 색을 보간하는 삼각형을 그립니다.

`--example quad`는 인덱스를 공유하는 사각형을, `--example multiple_shapes`는 여러 메시를 겹친 풍경을 그립니다. `render` 기능을 켠 뒤 `run_rendered(&mut app, WindowConfig::default(), Scene::triangle())`으로 장면을 표시할 수 있습니다. 카메라를 생략하면 정점 위치는 클립 공간 좌표이며 창 크기에 따라 그림의 가로와 세로가 각각 조정됩니다.

![Vulkan lavapipe로 렌더링한 여러 메시](docs/images/multiple_shapes.png)

[배경색](docs/images/clear_color.png) · [삼각형](docs/images/triangle.png) · [사각형](docs/images/quad.png) · [그래픽 검사](docs/TESTING.md#optional-rendering)

## 데스크톱 창 열기

데스크톱에서 `cargo run -p orvett --features window --example window`를 실행하세요. 창을 닫으면 앱이 종료됩니다. 명령 끝에 `-- --smoke`를 붙이면 고정 틱 3회 후 자동 종료됩니다. 이 예제는 빈 창을 생성하며 터미널에서 창 크기 변경을 확인할 수 있습니다.

`window` 기능을 켜고 메인 스레드에서 프로세스당 한 번 실행하세요.

```rust
use orvett::prelude::*;

fn main() -> Result<(), WindowError> {
    let mut app = App::default();
    run_window(&mut app, WindowConfig::default())
}
```

## 시뮬레이션 틱 세기

워크스페이스 내 실행 패키지의 `[dependencies]`에 `orvett.workspace = true`를 추가하고 아래 코드를 `src/main.rs`에 작성하세요.

```rust
use orvett::prelude::*;

fn main() -> Result<(), EngineError> {
    let mut app = App::default();
    app.world_mut().insert_resource(0_u64);
    app.add_system(Stage::FixedUpdate, |world, _| {
        *world.resource_mut::<u64>().unwrap() += 1;
    });
    app.run_ticks(10)?;
    app.shutdown()?;
    assert_eq!(app.world().resource::<u64>(), Some(&10));
    Ok(())
}
```

## 플랫폼과 기여 방법

Codex Cloud의 Linux x86_64에서 헤드리스 검사와 Xvfb 기반 X11 창 실행 검사를 통과했습니다. 렌더링은 Mesa Vulkan 소프트웨어 환경에서만 검증했습니다. Windows x86_64와 macOS의 Apple Silicon 및 x86_64는 검증 전입니다. Android와 WebAssembly는 장기 지원 목표입니다.

[기여 안내](CONTRIBUTING.md)를 읽고 [검사 절차](docs/TESTING.md)를 실행한 후 변경 사항에 테스트와 문서를 포함해 풀 리퀘스트를 제출해 주세요. [MIT 라이선스](LICENSE)를 따릅니다.

## 시간 진단과 오류 처리

세 번째 예제는 프레임 지연을 재현합니다. 프레임 실행 후에는 `app.clock().diagnostics()`, 시스템 안에서는 `ctx.clock.diagnostics()`로 현재 값을 읽습니다. 예정된 9틱 중 5틱은 처리 한도를 넘어 제외되고, 2틱은 실행되며, 2틱은 종료 요청으로 취소됩니다. 값은 프레임마다 초기화됩니다.

오류를 반환할 수 있는 시스템은 `add_fallible_system`에 등록하세요. 반환형은 `Result<(), E>`이며 E는 Display를 구현해야 합니다. 종료 처리 후 호출자에게 `EngineError::Systems`로 오류를 전달합니다. 0.0.1에서 이전할 때는 `app.shutdown()?`처럼 종료 결과를 처리하세요. EngineError는 이제 Copy를 구현하지 않으므로 필요한 경우 참조하거나 복제하세요.

## ECS 성능 측정

`cargo run --release -p ecs_bench`를 실행하면 엔티티 생성·삭제, 컴포넌트 갱신, 세 가지 조합의 컴포넌트 쿼리 측정 결과를 CSV로 출력합니다. 각 표본의 결과 검증은 측정 구간 밖에서 진행합니다. 두 컴포넌트를 조회할 때 저장된 개수에 따라 순회 방식을 선택하며, 엔티티와 반환 튜플의 순서는 유지합니다. 입력 조건과 Cloud 측정값은 [성능 문서](docs/PERFORMANCE.md)에 정리했습니다.

0.0.4에서는 두 컴포넌트 저장소 중 작은 쪽의 항목 수가 큰 쪽의 25% 이상이면 정렬된 키를 순서대로 병합합니다. 25% 미만이면 작은 저장소를 순회하며 큰 저장소에서 키를 조회합니다. [비교 테스트](docs/TESTING.md)에는 교집합이 없는 경우와 항목 수가 하나만 다른 경우도 포함합니다.

## 월드 상태 검사

`cargo run -p inspection`으로 임시 엔티티가 사라지기 전후의 통계를 비교할 수 있습니다. 실행 중인 앱에서는 다음과 같이 읽기 전용 API를 사용하세요.

```rust
let world = app.world();
let totals = world.stats();
println!("활성 엔티티 = {}", totals.entities);
for column in world.component_stats() {
    println!("{} = {}", column.type_name, column.count);
}
```

전체 통계에는 등록된 컴포넌트 타입 수와 현재 리소스 수도 포함됩니다. `world.component_count::<T>()`는 등록 전에는 `None`, 등록됐지만 비어 있으면 `Some(0)`을 반환합니다. 통계는 요청할 때만 조회하며 컴포넌트 값을 읽지 않습니다.

## 등록 시점 오류 처리

`cargo run -p registration`으로 앱이 실행 중에 들어온 초기화 시스템 등록 요청을 거부하고 계속 틱을 세는 과정을 확인하세요. 외부 입력에 따라 등록 시점이 달라진다면 `try_add_plugin`, `try_add_system`, `try_add_fallible_system`을 사용하세요. 반환형은 `Result<&mut App, RegistrationError>`입니다. 등록은 Ready 상태에서만 가능하며, Running과 Stopped에서는 오류에 현재 상태가 담깁니다. 시스템 등록 오류에는 요청한 실행 단계도 포함됩니다.

기존 `add_*` 메서드는 등록 시점이 잘못되면 여전히 패닉을 일으킵니다. `try_add_fallible_system`으로 등록한 시스템이 나중에 실행 중 오류를 반환하면 `EngineError::Systems`로 전달됩니다.

## 헤드리스 시나리오 재실행

`cargo run -p scenario`를 실행하면 독립된 앱에서 12틱의 위치와 속도를 비교합니다. 이어서 입력 하나를 변경한 예제로 7번째 틱에서 최초 차이가 발생하는지 확인합니다.

직접 비교하려면 [inputs.txt](examples/scenario/inputs.txt)를 복사해 수정하고 `cargo run -p scenario -- candidate.txt`를 실행하세요. 각 줄에 1부터 12 사이의 틱 번호와 부호 있는 정수 속도 변화량을 공백으로 구분해 입력합니다. 틱 번호는 오름차순이며 생략한 틱의 변화량은 0입니다. 내장 기준 입력과 비교해 일치하면 종료 코드 0, 차이가 있으면 2, 입력 오류가 있으면 1을 반환합니다. 자세한 내용은 [테스트 문서](docs/TESTING.md)를 참고하세요.

## 화면 없이 위치 보간 확인하기

`cargo run -p scenario --bin presentation`을 실행하면 7개 프레임의 이전 위치, 현재 위치, 표시 위치를 출력합니다. 독립적으로 실행한 기준 시나리오와 12개 체크포인트를 모두 비교합니다. 기존 `cargo run -p scenario` 명령은 입력 파일 비교에 그대로 사용합니다.

프레임을 진행한 뒤 `app.clock().interpolation_alpha()`로 최근 두 고정 틱 사이의 보간 비율을 구할 수 있습니다. 틱 경계에서는 비율이 0이므로 이전 위치가 표시됩니다. 이 방식에서는 표시가 고정 틱 한 구간만큼 늦습니다. 예제는 ECS 외부에서 표시 위치를 계산하며 그래픽 백엔드가 필요 없습니다.
