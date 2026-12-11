# Предрелизная подготовка в системе MarLine

- [Аннотация](annotation/annotation.pdf) и [исходник](annotation/annotation.tex).
- [Краткий отчёт](report/report.pdf) и [главный файл LaTeX](report/report.tex).

Краткий отчёт оформлен по [шаблону кафедры системного программирования СПбГУ](https://github.com/spbu-se/practice-templates/blob/main/brief-report/brief-report-template.tex).
Команды сборки запускаются из каталога соответствующего документа.

```sh
cd report
latexmk -xelatex report.tex
```

```sh
cd annotation
latexmk -xelatex annotation.tex
```
