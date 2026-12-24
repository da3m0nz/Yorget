/*
 * Minimal definitions of the Windows keyboard layout tables (the KBDTABLES
 * structure that win32k reads from a layout DLL). Only what persian_layout.c
 * needs. Field order and sizes follow the documented Windows ABI.
 *
 * BUILD_WOW6432: the 32-bit copy for SysWOW64 keeps every pointer in a
 * 64-bit slot, so 64-bit Windows can read it.
 */
#ifndef KBDTABLES_H
#define KBDTABLES_H

#include <windows.h>

#ifdef BUILD_WOW6432
#define KPTR(type, name) union { type name; unsigned __int64 name##_64; }
#else
#define KPTR(type, name) union { type name; }
#endif

/* modifier bits */
#define KBDBASE  0
#define KBDSHIFT 1
#define KBDCTRL  2
#define KBDALT   4
#define SHFT_INVALID 0x0F

/* scan code to virtual key flags */
#define KBDEXT     0x0100
#define KBDMULTIVK 0x0200
#define KBDSPECIAL 0x0400
#define KBDNUMPAD  0x0800

/* special characters */
#define WCH_NONE 0xF000

/* fLocaleFlags */
#define KBD_VERSION 1

typedef struct { BYTE Vk; BYTE ModBits; } VK_TO_BIT;

typedef struct {
    KPTR(const VK_TO_BIT *, pVkToBit);
    WORD wMaxModBits;
    BYTE ModNumber[3];
} MODIFIERS;

#define VK_TO_WCHARS(n) struct { BYTE VirtualKey; BYTE Attributes; WCHAR wch[n]; }
typedef VK_TO_WCHARS(1) VK_TO_WCHARS1;
typedef VK_TO_WCHARS(2) VK_TO_WCHARS2;
typedef VK_TO_WCHARS(3) VK_TO_WCHARS3;

typedef struct {
    KPTR(const void *, pVkToWchars);
    BYTE nModifications;
    BYTE cbSize;
} VK_TO_WCHAR_TABLE;

typedef struct { BYTE vsc; KPTR(const WCHAR *, pwsz); } VSC_LPWSTR;

typedef struct { BYTE Vsc; USHORT Vk; } VSC_VK;

typedef struct {
    KPTR(const MODIFIERS *, pCharModifiers);
    KPTR(const VK_TO_WCHAR_TABLE *, pVkToWcharTable);
    KPTR(const void *, pDeadKey);
    KPTR(const VSC_LPWSTR *, pKeyNames);
    KPTR(const VSC_LPWSTR *, pKeyNamesExt);
    KPTR(const void *, pKeyNamesDead);
    KPTR(const USHORT *, pusVSCtoVK);
    BYTE bMaxVSCtoVK;
    KPTR(const VSC_VK *, pVSCtoVK_E0);
    KPTR(const VSC_VK *, pVSCtoVK_E1);
    DWORD fLocaleFlags;
    BYTE nLgMax;
    BYTE cbLgEntry;
    KPTR(const void *, pLigature);
    DWORD dwType;
    DWORD dwSubType;
} KBDTABLES;

#endif
