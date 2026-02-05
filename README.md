# DetecionRansomware

Proyecto en Rust: arquitectura modular multiplataforma para detectar comportamiento típico de ransomware en tiempo real.

Estructura inicial y stubs para los módulos:
- main
- monitor_fs
- monitor_proc
- detector_comportamiento
- detector_pid
- motor_decision
- notificador
- logger
- config

Este repositorio contiene una implementación de ejemplo que simula eventos para demostrar el flujo: monitores -> detector -> detector_pid -> motor_decision -> notificador -> logger.

Run:

```bash
cargo run --release
```

Próximos pasos: reemplazar los stubs por integraciones reales (inotify/fanotify en Linux, ReadDirectoryChangesW/ETW en Windows) y añadir permisos/servicio.
