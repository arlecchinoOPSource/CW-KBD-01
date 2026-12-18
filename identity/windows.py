"""Compare each ICO payload with the native Windows icon resources."""
import ctypes as c
import struct
import sys
from pathlib import Path

dll = c.WinDLL("kernel32", use_last_error=True)
dll.LoadLibraryExW.restype = c.c_void_p
dll.FindResourceW.restype = c.c_void_p
dll.LoadResource.restype = c.c_void_p
dll.LockResource.restype = c.c_void_p
exe = c.c_void_p(dll.LoadLibraryExW(sys.argv[1], None, 2))
if not exe.value:
    raise c.WinError(c.get_last_error())

def resource(kind, number):
    ref = c.c_void_p(dll.FindResourceW(exe, number, kind))
    if not ref.value:
        raise c.WinError(c.get_last_error())
    handle = c.c_void_p(dll.LoadResource(exe, ref))
    return c.string_at(dll.LockResource(handle), dll.SizeofResource(exe, ref))

ico = Path("src-tauri/icons/icon.ico").read_bytes()
group = resource(14, 32512)  # Tauri WINDOWS_APP_ICON_RESOURCE_ID
assert group[:6] == ico[:6]
# Resource compilers can reorder the group and align data on word boundaries.
expected, actual = {}, {}
for index in range(struct.unpack_from("<H", ico, 4)[0]):
    size, offset = struct.unpack_from("<II", ico, 14 + index * 16)
    width = ico[6 + index * 16] or 256
    expected[width] = ico[offset:offset + size]
    rid = struct.unpack_from("<H", group, 18 + index * 14)[0]
    image = resource(3, rid)
    width = group[6 + index * 14] or 256
    print(f"Resource {rid}: {width}px, {len(image)} bytes")
    actual[width] = image
assert sorted(expected) == sorted(actual) == [16, 20, 24, 32, 40, 48, 64, 128, 256]
for width, png in expected.items():
    data = actual[width]
    assert data.startswith(png) and data[len(png):] in [bytes(i) for i in range(4)], (
        width, len(png), len(data), data[:16].hex())
print("Embedded application icon matches the supplied ICO")
