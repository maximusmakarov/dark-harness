Русский | [English](SIGNING.en.md)

# Политика подписи сборок

Целостность релизов Dark Harness проверяется через `SHA256SUMS`, GitHub build provenance
(attestation) и сборку из исходников по тегу.

## Windows

Windows-бинари и NSIS-установщик (`dshr-<version>-setup.exe`) сейчас распространяются
без Authenticode-подписи: ожидается заявка в SignPath Foundation (бесплатная подпись для
open-source проектов). После одобрения подпись Windows-артефактов будет выполняться
SignPath.io с сертификатом SignPath Foundation через GitHub Actions; до этого SmartScreen
может предупреждать о неизвестном издателе.

## macOS

`.app` собирается с ad-hoc-подписью без notarization: платный Apple Developer ID для
бесплатного проекта не используется. Пайплайн поддерживает Developer ID-подпись и
notarization при наличии соответствующих секретов.

## Проверка

```bash
shasum -a 256 -c SHA256SUMS
gh attestation verify <artifact> --repo maximusmakarov/dark-harness
```

Сообщения о подозрительных или скомпрометированных сборках: maximus.makarov@mail.ru.
