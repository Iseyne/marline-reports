# Измерения и проверки

В каталоге [validation-runs](validation-runs/README.md) собраны прогоны, на которые ссылается отчёт.

| Что проверяли | Где смотреть результат |
|---|---|
| Воспроизводимость хешера Palantir | [До исправления](validation-runs/hash-baseline.txt) и [после](validation-runs/hash-fixed.txt) |
| Исправления CDC, индекса, Palantir и скетчеров | [Лог тестов](validation-runs/regressions.txt) и [проверка CDC в release](validation-runs/release-cdc.txt) |
| Сквозные сценарии и примеры из документации | [Лог e2e](validation-runs/e2e.txt), [длительность стадий в CSV](validation-runs/e2e-latency.csv), [лог doctest’ов](validation-runs/doctests.txt) |
| Бенчмарк на исходниках Linux | [Три прогона в CSV](validation-runs/kernel-runs.csv) и [список входных файлов с SHA-256](validation-runs/kernel-subset.tsv) |
