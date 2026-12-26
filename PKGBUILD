# Maintainer: Ondřej Hošek <ondra.hosek@gmail.com>
pkgname=plymouth-theme-plywin11
pkgver=0.1.0
pkgrel=1
pkgdesc="Windows 11-inspired Plymouth theme"
arch=('x86_64')
url=""
license=('CC0-1.0')
depends=('plymouth')
makedepends=('cargo')
source=()
noextract=()
sha256sums=()

build() {
	cd ..
	chmod u+r pkg
	cargo build
	chmod u-r pkg
}

package() {
	cd ..
	install -Dm755 "target/debug/libplywin11.so" "$pkgdir/usr/lib/plymouth/plywin11.so"
	install -Dm644 "themes/plywin11/plywin11.plymouth" "$pkgdir/usr/share/plymouth/themes/plywin11/plywin11.plymouth"
}
