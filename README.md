# rt — Rust Ray Tracer

## English

`rt` is a dependency-free Rust ray tracer that renders a small scene of geometric
primitives to ASCII PPM (P3). It is the 01edu `rt` project, written in Rust.

### Features and architecture

- `vector.rs`: 3D vector arithmetic, dot and cross products, normalization,
  reflection, and Y-axis rotation.
- `ray.rs`: rays and oriented hit records.
- `shape.rs`: analytic intersections for spheres, infinite planes, axis-aligned
  cubes (including Y rotation), and finite cylinders with caps.
- `camera.rs`: a look-at camera that creates a normalized primary ray for each
  pixel.
- `light.rs` and `scene.rs`: point lights, ambient and diffuse shading, hard
  shadows, four preset scenes, and P3 image output.
- `color.rs`: clamping and conversion of normalized channels to 8-bit RGB.
- `main.rs`: command-line options and PPM output to standard output.

The renderer currently traces pixels sequentially and uses no external
dependencies.

### Requirements

- Rust and Cargo (edition 2021).

### Run

From the repository root:

```sh
cargo run --release
```

The default is scene 3 at 800×600. The program writes a P3 PPM image to standard
output, so redirect it to a file to save the render:

```sh
cargo run --release > output.ppm
```

Command-line options:

```text
--scene 1|2|3|4    Select a preset scene (default: 3)
--width PIXELS     Set image width (default: 800)
--height PIXELS    Set image height (default: 600)
--quick            Render at 160×120
--help, -h         Show usage
```

Examples:

```sh
cargo run --release -- --scene 1 --width 800 --height 600 > sphere.ppm
cargo run --release -- --scene 2 > plane-and-cube.ppm
cargo run --release -- --scene 3 > all-objects.ppm
cargo run --release -- --scene 4 > alternate-view.ppm
cargo run --release -- --quick > quick.ppm
```

The four required auditor renders (`sphere.ppm`, `plane-and-cube.ppm`,
`all-objects.ppm`, and `alternate-view.ppm`) are all 800×600. The quick preset
is an optional 160×120 preview.

The PPM files can be converted to PNG with an image utility such as Pillow.
The generated `sphere.png`, `plane-and-cube.png`, `all-objects.png`,
`alternate-view.png`, `quick.png`, and `output.png` are used by `index.html`.

### Creating objects, changing light, and moving the camera

Scene presets are assembled in `Scene::preset` in `src/scene.rs`. Shapes
implement the `Shape` trait and can be added to `scene.shapes` as boxed values.
For example, the following constructs a sphere, cube, plane, and cylinder using
the project's public types:

```rust
use rt::color::Color;
use rt::scene::Scene;
use rt::shape::{Cube, Cylinder, Plane, Sphere};
use rt::vector::Vec3;

let (mut scene, _camera) = Scene::preset(3, 800, 600);
scene.shapes.clear();
scene.shapes.push(Box::new(Sphere {
    center: Vec3::new(0.0, 1.0, 0.0),
    radius: 1.0,
    color: Color::new(0.85, 0.16, 0.12),
}));
scene.shapes.push(Box::new(Cube {
    center: Vec3::new(2.0, 0.75, 0.0),
    half_size: Vec3::new(0.75, 0.75, 0.75),
    rotation_y: 0.35,
    color: Color::new(0.12, 0.32, 0.85),
}));
scene.shapes.push(Box::new(Plane {
    point: Vec3::ZERO,
    normal: Vec3::new(0.0, 1.0, 0.0),
    color: Color::new(0.72, 0.72, 0.68),
}));
scene.shapes.push(Box::new(Cylinder {
    center: Vec3::new(-2.0, 0.7, 0.0),
    radius: 0.55,
    height: 1.4,
    rotation_y: 0.2,
    color: Color::new(0.15, 0.7, 0.3),
}));
```

In the same scene module, adjust `scene.lights` to change light position,
color, or brightness. For example, setting brightness to `0.7` and ambient
light to `0.12` makes the scene darker:

```rust
scene.lights[0].brightness = 0.7;
scene.ambient = 0.12;
```

To move or rotate a camera, change the `origin` and `target` passed to
`Camera::look_at` in `Scene::preset`; changing the target turns the camera.
For example:

```rust
use rt::camera::Camera;
use rt::vector::Vec3;

let camera = Camera::look_at(
    Vec3::new(6.0, 3.0, 5.0),
    Vec3::new(0.0, 0.8, 0.0),
    Vec3::new(0.0, 1.0, 0.0),
    45.0,
    800.0 / 600.0,
);
```

The vertical field of view and aspect ratio are also set there. The
`Vec3::rotate_y` helper is available for rotating vectors around the Y axis.
Preset 4 demonstrates a different camera position and viewing direction.

### Tests

Run the complete unit and documentation test suite with:

```sh
cargo test
```

The unit tests cover vector products and normalization, color clamping and
8-bit conversion, sphere/plane/cube/cylinder intersections, camera rays,
scene presets, and P3 output.

## Русский

`rt` — трассировщик лучей на Rust без внешних зависимостей. Он рендерит сцены
из геометрических примитивов в текстовый формат PPM (P3). Это проект 01edu
`rt`, написанный на Rust.

### Возможности и архитектура

- `vector.rs`: арифметика трёхмерных векторов, скалярное и векторное
  произведения, нормализация, отражение и поворот вокруг оси Y.
- `ray.rs`: лучи и записи о пересечениях с корректно ориентированными нормалями.
- `shape.rs`: аналитические пересечения со сферой, бесконечной плоскостью,
  осевым кубом (в том числе повёрнутым вокруг Y) и конечным цилиндром с крышками.
- `camera.rs`: камера, направленная на целевую точку, и расчёт первичного луча
  для каждого пикселя.
- `light.rs` и `scene.rs`: точечные источники, фоновое и рассеянное освещение,
  жёсткие тени, четыре готовые сцены и вывод изображения P3.
- `color.rs`: ограничение каналов цвета и преобразование в 8-битный RGB.
- `main.rs`: параметры командной строки и вывод PPM в стандартный поток.

Сейчас пиксели рендерятся последовательно; внешние зависимости не используются.

### Требования

- Установленные Rust и Cargo (edition 2021).

### Запуск

Из корневой папки репозитория выполните:

```sh
cargo run --release
```

По умолчанию рендерится сцена 3 размером 800×600. Программа выводит
изображение P3 PPM в стандартный поток; чтобы сохранить его в файл, используйте
перенаправление:

```sh
cargo run --release > output.ppm
```

Параметры командной строки:

```text
--scene 1|2|3|4    Выбрать готовую сцену (по умолчанию: 3)
--width PIXELS     Задать ширину изображения (по умолчанию: 800)
--height PIXELS    Задать высоту изображения (по умолчанию: 600)
--quick            Рендерить в разрешении 160×120
--help, -h         Показать справку
```

Примеры:

```sh
cargo run --release -- --scene 1 --width 800 --height 600 > sphere.ppm
cargo run --release -- --scene 2 > plane-and-cube.ppm
cargo run --release -- --scene 3 > all-objects.ppm
cargo run --release -- --scene 4 > alternate-view.ppm
cargo run --release -- --quick > quick.ppm
```

Четыре обязательных рендера для аудитора (`sphere.ppm`,
`plane-and-cube.ppm`, `all-objects.ppm` и `alternate-view.ppm`) имеют размер
800×600. Быстрый пресет — дополнительное превью размером 160×120.

PPM можно преобразовать в PNG с помощью графической утилиты, например Pillow.
Файлы `sphere.png`, `plane-and-cube.png`, `all-objects.png`,
`alternate-view.png`, `quick.png` и `output.png` используются в `index.html`.

### Создание объектов, настройка яркости и камеры

Готовые сцены собираются в `Scene::preset` файла `src/scene.rs`. Геометрические
типы реализуют trait `Shape`; новые объекты добавляются в `scene.shapes` как
боксированные значения. Пример создания сферы, куба, плоскости и цилиндра с
публичными типами проекта:

```rust
use rt::color::Color;
use rt::scene::Scene;
use rt::shape::{Cube, Cylinder, Plane, Sphere};
use rt::vector::Vec3;

let (mut scene, _camera) = Scene::preset(3, 800, 600);
scene.shapes.clear();
scene.shapes.push(Box::new(Sphere {
    center: Vec3::new(0.0, 1.0, 0.0),
    radius: 1.0,
    color: Color::new(0.85, 0.16, 0.12),
}));
scene.shapes.push(Box::new(Cube {
    center: Vec3::new(2.0, 0.75, 0.0),
    half_size: Vec3::new(0.75, 0.75, 0.75),
    rotation_y: 0.35,
    color: Color::new(0.12, 0.32, 0.85),
}));
scene.shapes.push(Box::new(Plane {
    point: Vec3::ZERO,
    normal: Vec3::new(0.0, 1.0, 0.0),
    color: Color::new(0.72, 0.72, 0.68),
}));
scene.shapes.push(Box::new(Cylinder {
    center: Vec3::new(-2.0, 0.7, 0.0),
    radius: 0.55,
    height: 1.4,
    rotation_y: 0.2,
    color: Color::new(0.15, 0.7, 0.3),
}));
```

В модуле сцены можно настроить `scene.lights`: положение, цвет и яркость
источника. Например, яркость `0.7` и фоновое освещение `0.12` делают сцену
темнее:

```rust
scene.lights[0].brightness = 0.7;
scene.ambient = 0.12;
```

Чтобы переместить камеру или изменить направление взгляда, поменяйте `origin`
и `target`, передаваемые в `Camera::look_at` внутри `Scene::preset`. Изменение
целевой точки поворачивает камеру. Например:

```rust
use rt::camera::Camera;
use rt::vector::Vec3;

let camera = Camera::look_at(
    Vec3::new(6.0, 3.0, 5.0),
    Vec3::new(0.0, 0.8, 0.0),
    Vec3::new(0.0, 1.0, 0.0),
    45.0,
    800.0 / 600.0,
);
```

Там же задаются вертикальный угол обзора и соотношение сторон. Для поворота
векторов вокруг оси Y доступен метод `Vec3::rotate_y`. В пресете 4 показаны
другое положение и направление камеры.

### Тесты

Запуск всех модульных и документационных тестов:

```sh
cargo test
```

Тесты проверяют векторные произведения и нормализацию, ограничение каналов
цвета и перевод в 8-битный формат, пересечения лучей со сферой, плоскостью,
кубом и цилиндром, лучи камеры, состав готовых сцен и вывод P3.
