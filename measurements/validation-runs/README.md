# Протокол проверок и измерений MarLine

Прогоны выполнены на Linux x86-64, Intel Core i9-13900H и Rust 1.98.1.
[Версии инструментов](environment.txt)

Прогоны для исправлений выполнены на коммите `cdbf8db` из ветки
[PR #26](https://github.com/SBC-avangard/marline/pull/26).

## Результаты проверок

| Проверка | Коммит | Результат |
|---|---|---|
| Суперпризнаки Palantir до исправления | `d5a2060` | 0 из 13 в каждом из пяти повторов |
| Суперпризнаки Palantir после исправления | `cdbf8db` | 13 из 13 в каждом из пяти повторов |
| CDC, индекс, Palantir и скетчеры | `cdbf8db` | 153 теста прошли, один пропущен |
| CDC в release | `cdbf8db` | 22 теста прошли |
| Сквозные сценарии с метриками и без | `9aae1f3` | 13 тестов прошли в каждом режиме |
| Примеры из документации | `10e5bc7` | 9 doctest’ов прошли |

## Как повторить проверки

Для каждого коммита используйте отдельную рабочую копию со своим каталогом сборки. Снимки зависимостей лежат в [Cargo.lock.snapshot](Cargo.lock.snapshot) для main, багфиксов и документации и [e2e-Cargo.lock.snapshot](e2e-Cargo.lock.snapshot) для e2e. Скопируйте нужный снимок под именем Cargo.lock в корень копии.

### Хешер Palantir

Один и тот же [код эксперимента](hash-probe.rs) скопирован как marline_palantir/tests/measurement_hash_probe.rs в копии d5a2060 и cdbf8db. В каждом из пяти повторов создаются два экземпляра хешера с уровнем выборки 7 и группами [4, 3, 2]. Обоим передаётся один фиксированный блок 8192 байта. Сравнение попарное по позициям. [До исправлений](hash-baseline.txt) · [После исправлений](hash-fixed.txt)

```sh
cargo test --offline --locked -p marline_palantir --test measurement_hash_probe -- --nocapture
```

### Регрессионные тесты

Прогоны на `cdbf8db`. [Лог debug](regressions.txt) · [Лог release](release-cdc.txt)

```sh
cargo test --offline --locked -p marline_cdc -p marline_index -p marline_palantir -p marline_sketcher
cargo test --offline --locked --release -p marline_cdc --lib
```

### Сквозные тесты

Прогоны на `9aae1f3`. Запуск с выводом метрик выполнен последовательно. В таблице длительностей указаны число наблюдений и тип значения. [Длительности CSV](e2e-latency.csv) · [Лог с метриками](e2e.txt) · [Лог без метрик](e2e-without-metrics.txt)

```sh
cargo test --offline --locked -p marline --test e2e_sbc --test e2e_palantir -- --nocapture --test-threads=1
cargo test --offline --locked -p marline --no-default-features --test e2e_sbc --test e2e_palantir
```

### Документационные тесты

Прогон на `10e5bc7`. [Лог](doctests.txt)

```sh
cargo test --offline --locked -p marline_scrub -p marline_index -p marline_metrics --doc
```

## Бенчмарк на выборке исходников Linux

Из каталога `kernel/` отобраны первые восемь файлов .c в лексикографическом порядке, присутствующих во всех девяти деревьях и имеющих размер от 16 до 96 КиБ в каждой версии. В выборке 72 файла, 2,98 МиБ. [Манифест путей, размеров и SHA-256](kernel-subset.tsv)

Перенесите файлы из манифеста в отдельный каталог, сохранив пути `linux-<версия>/kernel/<файл>`. На 9aae1f3 соберите бенчмарк в debug и запустите три отдельных процесса с тем же каталогом.

```sh
cargo build --offline --locked -p marline_palantir --bin palantir_metrics
for run in 1 2 3; do
  target/debug/palantir_metrics --regime release-chain --no-extract \
    --root /path/to/kernel-subset --tiers ODESS --out "kernel-run-$run.csv"
done
```

| Прогон | Время, с |   CDC | Итоговая дедупликация | Сохранено, МиБ |
| ------ | -------: | ----: | --------------------: | -------------: |
| 1      |    0,870 | 1,156 |                 2,506 |          1,190 |
| 2      |    0,647 | 1,156 |                 3,182 |          0,937 |
| 3      |    0,705 | 1,156 |                 3,010 |          0,991 |

Во всех запусках использован Gdelta и одноуровневая конфигурация ODESS. Таймер включает чтение входных файлов и обработку. Коэффициент CDC совпал, итоговый коэффициент изменялся между процессами. Причина разброса в этом эксперименте не установлена. Результаты относятся к выбранным файлам и режиму debug.

[Результаты трёх прогонов в CSV](kernel-runs.csv)
