/*
 * Persian Layout: keyboard layout for Windows (Persian, Iran: 0429).
 *
 * Unshifted keys follow the familiar Windows Persian layout, with Persian
 * digits. Shift adds the characters a Persian writer needs:
 *   Shift+Space  ZWNJ (نیم‌فاصله)        Shift+G  ـٔـ (یای کوتاه، خانهٔ)
 *   Shift+R      ٬ thousands separator   Shift+U  ٫ decimal separator
 *   Shift+J      ـ kashida               Shift+5  ٪
 *   Shift+Q/W/E/A/S/D/F  diacritics      Shift+K/L  » «
 *   `  ÷ and ×
 *
 * Build: see build.ps1 (MSVC) or Makefile (mingw). Yorget installs it.
 */
#include "kbdtables.h"

/* Shift, Ctrl and Alt; the layout uses three columns: base, Shift, Ctrl. */
static const VK_TO_BIT vk_to_bits[] = {
    { VK_SHIFT,   KBDSHIFT },
    { VK_CONTROL, KBDCTRL  },
    { VK_MENU,    KBDALT   },
    { 0, 0 }
};

static const MODIFIERS char_modifiers = {
    { vk_to_bits },
    2,          /* highest modifier bits used: Ctrl */
    { 0,        /* 000 = base   */
      1,        /* 001 = Shift  */
      2 }       /* 010 = Ctrl   */
};

/* Characters: base, Shift, Ctrl. */
static const VK_TO_WCHARS3 vk_to_wchars3[] = {
    { '1',            0, { 0x06f1  , 0x0021  , WCH_NONE } }, /* ۱  |  !  |  - */
    { '2',            0, { 0x06f2  , 0x0040  , WCH_NONE } }, /* ۲  |  @  |  - */
    { '3',            0, { 0x06f3  , 0x0023  , WCH_NONE } }, /* ۳  |  #  |  - */
    { '4',            0, { 0x06f4  , 0x0024  , WCH_NONE } }, /* ۴  |  $  |  - */
    { '5',            0, { 0x06f5  , 0x066a  , WCH_NONE } }, /* ۵  |  ٪  |  - */
    { '6',            0, { 0x06f6  , 0x005e  , WCH_NONE } }, /* ۶  |  ^  |  - */
    { '7',            0, { 0x06f7  , 0x0026  , WCH_NONE } }, /* ۷  |  &  |  - */
    { '8',            0, { 0x06f8  , 0x002a  , WCH_NONE } }, /* ۸  |  *  |  - */
    { '9',            0, { 0x06f9  , 0x0029  , WCH_NONE } }, /* ۹  |  )  |  - */
    { '0',            0, { 0x06f0  , 0x0028  , WCH_NONE } }, /* ۰  |  (  |  - */
    { VK_OEM_MINUS,   0, { 0x002d  , 0x005f  , WCH_NONE } }, /* -  |  _  |  - */
    { VK_OEM_PLUS,    0, { 0x003d  , 0x002b  , WCH_NONE } }, /* =  |  +  |  - */
    { 'Q',            0, { 0x0636  , 0x064b  , WCH_NONE } }, /* ض  |  ـًـ Arabic Fathatan  |  - */
    { 'W',            0, { 0x0635  , 0x0652  , WCH_NONE } }, /* ص  |  ـْـ Arabic Sukun  |  - */
    { 'E',            0, { 0x062b  , 0x064d  , WCH_NONE } }, /* ث  |  ـٍـ Arabic Kasratan  |  - */
    { 'R',            0, { 0x0642  , 0x066c  , WCH_NONE } }, /* ق  |  ٬  |  - */
    { 'T',            0, { 0x0641  , 0x060c  , WCH_NONE } }, /* ف  |  ،  |  - */
    { 'Y',            0, { 0x063a  , 0x061b  , WCH_NONE } }, /* غ  |  ؛  |  - */
    { 'U',            0, { 0x0639  , 0x066b  , WCH_NONE } }, /* ع  |  ٫  |  - */
    { 'I',            0, { 0x0647  , 0x005d  , WCH_NONE } }, /* ه  |  ]  |  - */
    { 'O',            0, { 0x062e  , 0x005b  , WCH_NONE } }, /* خ  |  [  |  - */
    { 'P',            0, { 0x062d  , 0x005c  , WCH_NONE } }, /* ح  |  \  |  - */
    { VK_OEM_4,       0, { 0x062c  , 0x007d  , 0x001b   } }, /* ج  |  }  |  escape */
    { VK_OEM_6,       0, { 0x0686  , 0x007b  , 0x001d   } }, /* چ  |  {  |  GS */
    { 'A',            0, { 0x0634  , 0x064e  , WCH_NONE } }, /* ش  |  ـَـ Arabic Fatha  |  - */
    { 'S',            0, { 0x0633  , 0x064f  , WCH_NONE } }, /* س  |  ـُـ Arabic Damma  |  - */
    { 'D',            0, { 0x06cc  , 0x0650  , WCH_NONE } }, /* ی  |  ـِـ Arabic Kasra  |  - */
    { 'F',            0, { 0x0628  , 0x0651  , WCH_NONE } }, /* ب  |  ـّـ Arabic Shadda  |  - */
    { 'G',            0, { 0x0644  , 0x0654  , WCH_NONE } }, /* ل  |  ـٔـ Arabic Hamza Above  |  - */
    { 'H',            0, { 0x0627  , 0x0622  , WCH_NONE } }, /* ا  |  آ  |  - */
    { 'J',            0, { 0x062a  , 0x0640  , WCH_NONE } }, /* ت  |  ـ  |  - */
    { 'K',            0, { 0x0646  , 0x00bb  , WCH_NONE } }, /* ن  |  »  |  - */
    { 'L',            0, { 0x0645  , 0x00ab  , WCH_NONE } }, /* م  |  «  |  - */
    { VK_OEM_1,       0, { 0x06a9  , 0x003a  , WCH_NONE } }, /* ک  |  :  |  - */
    { VK_OEM_7,       0, { 0x06af  , 0x0022  , WCH_NONE } }, /* گ  |  "  |  - */
    { VK_OEM_3,       0, { 0x00f7  , 0x00d7  , WCH_NONE } }, /* ÷  |  ×  |  - */
    { VK_OEM_5,       0, { 0x067e  , 0x007c  , 0x001c   } }, /* پ  |  |  |  FS */
    { 'Z',            0, { 0x0638  , 0x0629  , WCH_NONE } }, /* ظ  |  ة  |  - */
    { 'X',            0, { 0x0637  , 0x064a  , WCH_NONE } }, /* ط  |  ي  |  - */
    { 'C',            0, { 0x0632  , 0x0698  , WCH_NONE } }, /* ز  |  ژ  |  - */
    { 'V',            0, { 0x0631  , 0x0624  , WCH_NONE } }, /* ر  |  ؤ  |  - */
    { 'B',            0, { 0x0630  , 0x0643  , WCH_NONE } }, /* ذ  |  ك  |  - */
    { 'N',            0, { 0x062f  , 0x0623  , WCH_NONE } }, /* د  |  أ  |  - */
    { 'M',            0, { 0x0626  , 0x0621  , WCH_NONE } }, /* ئ  |  ء  |  - */
    { VK_OEM_COMMA,   0, { 0x0648  , 0x003e  , WCH_NONE } }, /* و  |  >  |  - */
    { VK_OEM_PERIOD,  0, { 0x002e  , 0x003c  , WCH_NONE } }, /* .  |  <  |  - */
    { VK_OEM_2,       0, { 0x002f  , 0x061f  , WCH_NONE } }, /* /  |  ؟  |  - */
    { VK_SPACE,       0, { 0x0020  , 0x200c  , 0x0020   } }, /* space  |  ZWNJ (نیم‌فاصله)  |  space */
    { VK_OEM_102,     0, { 0x005c  , 0x007c  , WCH_NONE } }, /* \  |  |  |  - */
    { VK_DECIMAL,     0, { 0x002e  , 0x002e  , WCH_NONE } }, /* .  |  .  |  - */
    { VK_BACK,        0, { 0x0008  , 0x0008  , 0x007f   } }, /* backspace  |  backspace  |  delete */
    { VK_ESCAPE,      0, { 0x001b  , 0x001b  , 0x001b   } }, /* escape  |  escape  |  escape */
    { VK_RETURN,      0, { 0x000d  , 0x000d  , 0x000a   } }, /* enter  |  enter  |  line feed */
    { VK_CANCEL,      0, { 0x0003  , 0x0003  , 0x0003   } }, /* break  |  break  |  break */
    { 0, 0, { 0, 0, 0 } }
};

/* Characters: base, Shift. */
static const VK_TO_WCHARS2 vk_to_wchars2[] = {
    { VK_TAB,         0, { 0x0009  , 0x0009   } }, /* tab  |  tab */
    { VK_ADD,         0, { 0x002b  , 0x002b   } }, /* +  |  + */
    { VK_DIVIDE,      0, { 0x002f  , 0x002f   } }, /* /  |  / */
    { VK_MULTIPLY,    0, { 0x002a  , 0x002a   } }, /* *  |  * */
    { VK_SUBTRACT,    0, { 0x002d  , 0x002d   } }, /* -  |  - */
    { 0, 0, { 0, 0 } }
};

/* Characters: base. */
static const VK_TO_WCHARS1 vk_to_wchars1[] = {
    { VK_NUMPAD0,     0, { 0x0030   } }, /* 0 */
    { VK_NUMPAD1,     0, { 0x0031   } }, /* 1 */
    { VK_NUMPAD2,     0, { 0x0032   } }, /* 2 */
    { VK_NUMPAD3,     0, { 0x0033   } }, /* 3 */
    { VK_NUMPAD4,     0, { 0x0034   } }, /* 4 */
    { VK_NUMPAD5,     0, { 0x0035   } }, /* 5 */
    { VK_NUMPAD6,     0, { 0x0036   } }, /* 6 */
    { VK_NUMPAD7,     0, { 0x0037   } }, /* 7 */
    { VK_NUMPAD8,     0, { 0x0038   } }, /* 8 */
    { VK_NUMPAD9,     0, { 0x0039   } }, /* 9 */
    { 0, 0, { 0 } }
};

static const VK_TO_WCHAR_TABLE vk_to_wchar_table[] = {
    { { vk_to_wchars3 }, 3, sizeof(vk_to_wchars3[0]) },
    { { vk_to_wchars2 }, 2, sizeof(vk_to_wchars2[0]) },
    { { vk_to_wchars1 }, 1, sizeof(vk_to_wchars1[0]) },
    { { NULL }, 0, 0 }
};

/* Scan code (set 1) to virtual key, scan codes 0x00 to 0x7e. */
static const USHORT vsc_to_vk[] = {
    0x00ff, 0x001b, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035, 0x0036,   /* 00 */
    0x0037, 0x0038, 0x0039, 0x0030, 0x00bd, 0x00bb, 0x0008, 0x0009,   /* 08 */
    0x0051, 0x0057, 0x0045, 0x0052, 0x0054, 0x0059, 0x0055, 0x0049,   /* 10 */
    0x004f, 0x0050, 0x00db, 0x00dd, 0x000d, 0x00a2, 0x0041, 0x0053,   /* 18 */
    0x0044, 0x0046, 0x0047, 0x0048, 0x004a, 0x004b, 0x004c, 0x00ba,   /* 20 */
    0x00de, 0x00c0, 0x00a0, 0x00dc, 0x005a, 0x0058, 0x0043, 0x0056,   /* 28 */
    0x0042, 0x004e, 0x004d, 0x00bc, 0x00be, 0x00bf, 0x01a1, 0x026a,   /* 30 */
    0x00a4, 0x0020, 0x0014, 0x0070, 0x0071, 0x0072, 0x0073, 0x0074,   /* 38 */
    0x0075, 0x0076, 0x0077, 0x0078, 0x0079, 0x0390, 0x0291, 0x0c24,   /* 40 */
    0x0c26, 0x0c21, 0x006d, 0x0c25, 0x0c0c, 0x0c27, 0x006b, 0x0c23,   /* 48 */
    0x0c28, 0x0c22, 0x0c2d, 0x0c2e, 0x002c, 0x00ff, 0x00e2, 0x007a,   /* 50 */
    0x007b, 0x000c, 0x00ee, 0x00f1, 0x00ea, 0x00f9, 0x00f5, 0x00f3,   /* 58 */
    0x00ff, 0x00ff, 0x00fb, 0x002f, 0x007c, 0x007d, 0x007e, 0x007f,   /* 60 */
    0x0080, 0x0081, 0x0082, 0x0083, 0x0084, 0x0085, 0x0086, 0x00ed,   /* 68 */
    0x00ff, 0x00e9, 0x00ff, 0x00c1, 0x00ff, 0x00ff, 0x0087, 0x00ff,   /* 70 */
    0x00ff, 0x00ff, 0x00ff, 0x00eb, 0x0009, 0x00ff, 0x00c2,   /* 78 */
};

static const VSC_VK vsc_to_vk_e0[] = {
    { 0x10, 0x01b1 },
    { 0x19, 0x01b0 },
    { 0x1d, 0x01a3 },
    { 0x20, 0x01ad },
    { 0x21, 0x01b7 },
    { 0x22, 0x01b3 },
    { 0x24, 0x01b2 },
    { 0x2e, 0x01ae },
    { 0x30, 0x01af },
    { 0x32, 0x01ac },
    { 0x35, 0x016f },
    { 0x37, 0x012c },
    { 0x38, 0x01a5 },
    { 0x47, 0x0124 },
    { 0x48, 0x0126 },
    { 0x49, 0x0121 },
    { 0x4b, 0x0125 },
    { 0x4d, 0x0127 },
    { 0x4f, 0x0123 },
    { 0x50, 0x0128 },
    { 0x51, 0x0122 },
    { 0x52, 0x012d },
    { 0x53, 0x012e },
    { 0x5b, 0x015b },
    { 0x5c, 0x015c },
    { 0x5d, 0x015d },
    { 0x5f, 0x015f },
    { 0x65, 0x01aa },
    { 0x66, 0x01ab },
    { 0x67, 0x01a8 },
    { 0x68, 0x01a9 },
    { 0x69, 0x01a7 },
    { 0x6a, 0x01a6 },
    { 0x6b, 0x01b6 },
    { 0x6c, 0x01b4 },
    { 0x6d, 0x01b5 },
    { 0x1c, 0x010d },
    { 0x46, 0x0103 },
    { 0, 0 }
};

static const VSC_VK vsc_to_vk_e1[] = {
    { 0x1d, 0x0013 },
    { 0, 0 }
};

static const VSC_LPWSTR key_names[] = {
    { 0x01, { L"Esc" } },
    { 0x0e, { L"Backspace" } },
    { 0x0f, { L"Tab" } },
    { 0x1c, { L"Enter" } },
    { 0x1d, { L"Ctrl" } },
    { 0x2a, { L"Shift" } },
    { 0x36, { L"Right Shift" } },
    { 0x37, { L"Num *" } },
    { 0x38, { L"Alt" } },
    { 0x39, { L"Space" } },
    { 0x3a, { L"Caps Lock" } },
    { 0x3b, { L"F1" } },
    { 0x3c, { L"F2" } },
    { 0x3d, { L"F3" } },
    { 0x3e, { L"F4" } },
    { 0x3f, { L"F5" } },
    { 0x40, { L"F6" } },
    { 0x41, { L"F7" } },
    { 0x42, { L"F8" } },
    { 0x43, { L"F9" } },
    { 0x44, { L"F10" } },
    { 0x45, { L"Pause" } },
    { 0x46, { L"Scroll Lock" } },
    { 0x47, { L"Num 7" } },
    { 0x48, { L"Num 8" } },
    { 0x49, { L"Num 9" } },
    { 0x4a, { L"Num -" } },
    { 0x4b, { L"Num 4" } },
    { 0x4c, { L"Num 5" } },
    { 0x4d, { L"Num 6" } },
    { 0x4e, { L"Num +" } },
    { 0x4f, { L"Num 1" } },
    { 0x50, { L"Num 2" } },
    { 0x51, { L"Num 3" } },
    { 0x52, { L"Num 0" } },
    { 0x53, { L"Num Del" } },
    { 0x54, { L"Sys Req" } },
    { 0x57, { L"F11" } },
    { 0x58, { L"F12" } },
    { 0x7c, { L"F13" } },
    { 0x7d, { L"F14" } },
    { 0x7e, { L"F15" } },
    { 0x7f, { L"F16" } },
    { 0x80, { L"F17" } },
    { 0x81, { L"F18" } },
    { 0x82, { L"F19" } },
    { 0x83, { L"F20" } },
    { 0x84, { L"F21" } },
    { 0x85, { L"F22" } },
    { 0x86, { L"F23" } },
    { 0x87, { L"F24" } },
    { 0, { NULL } }
};

static const VSC_LPWSTR key_names_ext[] = {
    { 0x1c, { L"Num Enter" } },
    { 0x1d, { L"Right Ctrl" } },
    { 0x35, { L"Num /" } },
    { 0x37, { L"Prnt Scrn" } },
    { 0x38, { L"Right Alt" } },
    { 0x45, { L"Num Lock" } },
    { 0x46, { L"Break" } },
    { 0x47, { L"Home" } },
    { 0x48, { L"Up" } },
    { 0x49, { L"Page Up" } },
    { 0x4b, { L"Left" } },
    { 0x4d, { L"Right" } },
    { 0x4f, { L"End" } },
    { 0x50, { L"Down" } },
    { 0x51, { L"Page Down" } },
    { 0x52, { L"Insert" } },
    { 0x53, { L"Delete" } },
    { 0x54, { L"<00>" } },
    { 0x56, { L"Help" } },
    { 0x5b, { L"Left Windows" } },
    { 0x5c, { L"Right Windows" } },
    { 0x5d, { L"Application" } },
    { 0, { NULL } }
};

static const KBDTABLES kbd_tables = {
    { &char_modifiers },
    { vk_to_wchar_table },
    { NULL },                       /* no dead keys */
    { key_names },
    { key_names_ext },
    { NULL },                       /* no dead key names */
    { vsc_to_vk },
    sizeof(vsc_to_vk) / sizeof(vsc_to_vk[0]),
    { vsc_to_vk_e0 },
    { vsc_to_vk_e1 },
    MAKELONG(0, KBD_VERSION),       /* no AltGr, no Shift Lock */
    0, 0, { NULL },                 /* no ligatures */
    0, 0
};

#ifdef BUILD_WOW6432
/* SysWOW64 copy: the table address is returned as a 64-bit value. */
__declspec(dllexport) unsigned __int64 KbdLayerDescriptor(void)
{
    return (unsigned __int64)(ULONG_PTR)&kbd_tables;
}
#else
__declspec(dllexport) const KBDTABLES *KbdLayerDescriptor(void)
{
    return &kbd_tables;
}
#endif
