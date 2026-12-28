# plywin11

Plymouth boot screen inspired (a bit too much) by Windows 11.

Supported modes:

* silent boot (console output hidden)

* password request (unlock LUKS drive)

## Building

1. Obtain a Rust toolchain, `libclang`, and the header files for `plymouth` (probably in `libplymouth-dev` or similar).

2. Grab `C:\Windows\Boot\Fonts\segoe_slboot.ttf` from your properly licensed Windows 11 copy and store it as `./data/segoe_slboot.ttf`.

3. `cargo build`

4. Copy `./target/debug/libplywin11.so` to `/usr/lib/plymouth/plywin11.so`.

5. Copy `./themes/plywin11/plywin11.plymouth` to `/usr/share/plymouth/themes/plywin11/plywin11.plymouth`.

6. Run `plymouth-set-default-theme -R plywin11`.

7. Ensure you have `splash` as one of your kernel command line arguments.

8. Reboot.

## Screenshots

Regular boot, inspired by the Windows 11 boot screen:

![](doc/screenshots/booting.png)

Disk password prompt (percentage increases/decreases with each character typed), inspired by the Windows 11 BSoD:

![](doc/screenshots/diskpw.png)
