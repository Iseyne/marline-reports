# Предрелизная подготовка в системе MarLine

- [Аннотация](annotation/annotation.pdf) и [исходник](annotation/annotation.tex).
- [Заготовка отчёта](report/report.pdf) и [главный файл LaTeX](report/report.tex).

Отчёт оформлен по [шаблону СПбГУ](https://github.com/spbu-se/matmex-diploma-template).
В каталоге `report/` лежат титульный лист, шесть разделов и файлы шаблона.
Команды сборки запускаются из каталога соответствующего документа.

```sh
cd report
latexmk -xelatex report.tex
```

```sh
cd annotation
latexmk -xelatex annotation.tex
```
