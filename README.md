<p align="center"><img src="docs/veloz/icono.svg" width="120" alt="Icono de Veloz"></p>
<h1 align="center">Veloz</h1>
<p align="center">Explorador de archivos para Windows 11, escrito en Rust.<br><b>Español</b> · <a href="#english">English</a></p>

Veloz es una versión modificada de **[rustyfiles](https://github.com/gelenmedya/rustyfiles) 1.3.4, creado por Özer Güzel (gelenmedya)**. Casi todo el código viene de ese proyecto; aquí están nuestros cambios. No es un proyecto oficial de rustyfiles ni está respaldado por su autor. Si te resulta útil, [apoya también al original](https://github.com/sponsors/gelenmedya).

## Descargar

**[Descargar Veloz para Windows 11 (x64)](https://github.com/GabinoTechOs/veloz/releases/latest)**: portátil, sin instalación. Descomprime el ZIP en una carpeta fija y abre `current\rustyfiles.exe`. Como no está firmado, Windows puede avisar de que el editor es desconocido; en la página de descarga está el SHA-256 para comprobar el archivo.

## 4,7 veces más rápido que rustyfiles copiando archivos pequeños en un disco duro

Copiar 20.000 archivos de 4 KB, en 200 carpetas, dentro del mismo disco duro mecánico:

| Programa | Tiempo (mediana) | Todas las pruebas |
|---|---|---|
| **Veloz** | **14,3 s** | 12,1 · 14,3 · 14,4 s |
| robocopy (`/MT:1`) | 15,4 s | 2 pruebas |
| rustyfiles 1.3.4 | 67,0 s | 64,5 · 67,0 · 69,1 s |

**Por qué:** rustyfiles reparte los archivos entre carpetas, lo que ayuda en un SSD pero obliga a un disco mecánico a saltar de un sitio a otro. Veloz copia carpeta por carpeta cuando usa un solo hilo.

**Cómo lo medimos:** los dos motores compilados igual, con el orden alternado y el origen fuera de la memoria caché antes de cada prueba. Disco Seagate ST1000DM010 de 1 TB, Ryzen 7 5800X, 32 GB de RAM y Windows 11.

**Dónde no esperamos diferencia:** en un SSD, Veloz copia con varios hilos y el mismo orden que rustyfiles; no lo hemos medido. Los movimientos entre discos sí pueden tardar más que en rustyfiles, porque Veloz espera a que la copia esté escrita. Es una sola máquina y un solo tipo de copia; en la tuya puede variar.

## Qué cambia frente a rustyfiles 1.3.4

- **Movimientos entre discos protegidos contra cortes de luz.** Los originales se borran solo cuando la copia está escrita en el disco, no solo en la memoria de Windows. Si un movimiento se interrumpe, al reanudarlo se compara el contenido de lo ya copiado.
- **Copias de archivos pequeños 4,7 veces más rápidas en un disco duro**, según la prueba de arriba.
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

Changes: moves between drives delete the sources only after the copies are written to the disk, and a resumed move compares contents; single-threaded copies go folder by folder, **4.7× faster on a hard disk** (20,000 files of 4 KB on the same drive: 67.0 s with rustyfiles, 14.3 s with Veloz, medians of 3 runs on one PC; no difference expected on SSDs, not measured); copies are checked by size and date by default; upstream auto-updates are off; start-up follows a moved folder; own name, icon and data folder.

[Download the portable build](https://github.com/GabinoTechOs/veloz/releases/latest) (unsigned) or build it with the command above. MIT licensed, like the original.
