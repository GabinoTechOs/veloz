<p align="center"><img src="docs/veloz/icono.svg" width="120" alt="Icono de Veloz"></p>
<h1 align="center">Veloz</h1>
<p align="center">Explorador de archivos para Windows 11, escrito en Rust.<br><b>Español</b> · <a href="#english">English</a></p>

Veloz es una versión modificada de **[rustyfiles](https://github.com/gelenmedya/rustyfiles) 1.3.4, creado por Özer Güzel (gelenmedya)**. Casi todo el código viene de ese proyecto; aquí están nuestros cambios. No es un proyecto oficial de rustyfiles ni está respaldado por su autor. Si te resulta útil, [apoya también al original](https://github.com/sponsors/gelenmedya).

## Qué cambia frente a rustyfiles 1.3.4

- **Movimientos entre discos protegidos contra cortes de luz.** Los originales se borran solo cuando la copia está escrita en el disco, no solo en la memoria de Windows. Si un movimiento se interrumpe, al reanudarlo se compara el contenido de lo ya copiado.
- **Copias más rápidas en discos mecánicos.** Con un solo hilo copia carpeta por carpeta. En nuestro equipo, 20.000 archivos pequeños en el mismo disco duro pasaron de 67 s a 14 s (mediana de 3 pruebas; robocopy, 15 s).
- **Comprobación por tamaño y fecha activada** de forma predeterminada en todas las copias.
- **Sin actualizaciones automáticas.** Las del proyecto original reemplazarían a Veloz.
- **El arranque con Windows sigue al programa** si mueves su carpeta.
- Nombre, icono y carpeta de datos propios.

## Compilar

Necesitas Windows 11, [Rust](https://rustup.rs) y las herramientas de C++ de Visual Studio 2022.

```powershell
cargo build --locked --release -p rf-app -p rf-launcher -p rf-dialog -p rf-elevate -p rf-shellguard
```

Para una copia portátil, crea una carpeta con un archivo vacío llamado `.portable` y una subcarpeta `current`. Copia en `current`, desde `target\release`:

- `rustyfiles.exe`
- `directlook.exe`
- `rustyfiles_dialog.dll`
- `rustyfiles-elevated.exe` (opciones de administrador)
- `rustyfiles-shellguard.exe` (Dock)

Abre `current\rustyfiles.exe`. El ejecutable conserva ese nombre porque el código lo busca así.

## Antes de usarlo

- Es un proyecto personal y los ejecutables no están firmados. Haz copia de seguridad de lo importante.
- Antes de borrar o mover su carpeta, desactiva en Configuración la apertura de carpetas, los diálogos y el arranque con Windows.
- Los arreglos de seguridad del original no llegan solos: hay que incorporarlos.
- La versión para macOS (`macos/`) viene del original y no la hemos probado.

## Licencia

[MIT](LICENSE), igual que el original. Conserva `LICENSE` y [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) en cualquier copia. Los temas de `themes/` tienen sus propias licencias.

---

## English

Veloz is a modified version of **[rustyfiles](https://github.com/gelenmedya/rustyfiles) 1.3.4 by Özer Güzel (gelenmedya)**, a Windows 11 file manager written in Rust. Most of the code comes from the original project. This is not an official rustyfiles project and its author does not endorse it.

Changes: moves between drives delete the sources only after the copies are written to the disk, and a resumed move compares contents; single-threaded copies go folder by folder (20,000 small files on one hard disk: 67 s before, 14 s after, on our PC); copies are checked by size and date by default; upstream auto-updates are off; start-up follows a moved folder; own name, icon and data folder.

Build with the command above. MIT licensed, like the original.
