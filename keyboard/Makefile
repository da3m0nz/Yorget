# Builds the layout with mingw-w64 (for development and checks on Linux).
# Release builds come from build.ps1 (MSVC) in CI.
CFLAGS  = -O2 -Wall -Wno-missing-braces -ffreestanding -fno-asynchronous-unwind-tables -fno-stack-protector
LDFLAGS = -shared -nostdlib -Wl,--subsystem,native -Wl,-e,0 -Wl,--exclude-all-symbols

all: out/x64/kbdfapl.dll out/x86/kbdfapl.dll out/wow64/kbdfapl.dll

out/x64/kbdfapl.dll: persian_layout.c kbdtables.h persian_layout.rc
	mkdir -p $(@D)
	x86_64-w64-mingw32-windres persian_layout.rc -O coff -o $(@D)/res.o
	x86_64-w64-mingw32-gcc $(CFLAGS) $(LDFLAGS) persian_layout.c $(@D)/res.o -o $@

out/x86/kbdfapl.dll: persian_layout.c kbdtables.h persian_layout.rc
	mkdir -p $(@D)
	i686-w64-mingw32-windres persian_layout.rc -O coff -o $(@D)/res.o
	i686-w64-mingw32-gcc $(CFLAGS) $(LDFLAGS) persian_layout.c $(@D)/res.o -o $@

out/wow64/kbdfapl.dll: persian_layout.c kbdtables.h persian_layout.rc
	mkdir -p $(@D)
	i686-w64-mingw32-windres persian_layout.rc -O coff -o $(@D)/res.o
	i686-w64-mingw32-gcc $(CFLAGS) -DBUILD_WOW6432 $(LDFLAGS) persian_layout.c $(@D)/res.o -o $@

clean:
	rm -rf out
