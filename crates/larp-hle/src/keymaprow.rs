//! The native row of the "Mouse e teclado" page (`crate::keymapscreen`, K4):
//! [conflict mark] | action | key 1 cell | key 2 cell, each cell with its own
//! focus, hover and click, built only from the title's own UI pieces (build
//! 1.0.2.1, RVAs from the preferred base `0x140000000`). Studies:
//! `RE\ui\investigacao-linha-teclas-l1.md` (the plan, E0-E5),
//! `RE\ui\investigacao-gta6-linha-nativa.md` (type -> prefab, pool, risks).
//!
//! Off by default: `LARP_KEYMAP_ROW_STAGE=0..2` (0 = the current
//! single-column rows). The page runs the steps up to the one asked, so each
//! can be tried alone:
//! 1. build our prefabs from the title's own `GeneralInfo` prefab
//!    (`settings_menu/controls/list_items/settings_list_item_value`), load
//!    them with the title's own parser (`0x9df920`, the `MetaDataStore`'s
//!    memory load) and put them in the prefab registry (`0x18e4f70`),
//!    checked with its lookup (`0x225b130`);
//! 2. the page's rows get the type `LarpKeymapRow` (`+0x34`) and the list's
//!    type -> prefab lookup (`0x230eaa0`, detoured) answers our prefab for it:
//!    the identical copy of `GeneralInfo` (the page looks as today) or, with
//!    `LARP_KEYMAP_ROW_DESC=1`, the one whose value column shows the row's
//!    `Description` as rich text (the keys, as icons, on the right).
//!
//! **No prefab file is shipped.** When the title's `MetaDataStore` hands the
//! `GeneralInfo` prefab (an RBF0 document) to its parser, the detour on
//! `0x9df920` keeps a copy of those bytes ([`captured`]). Step 1 decodes it
//! (`larp_game::rbf0`) and applies the patch written below ([`patch_copy`],
//! [`patch_desc`]): a new `Id`, and for the value column one link
//! `Text <- Description` in place of `Converter`/`RawText <- Value`, with
//! `IsRichText`. Nothing else of the document changes.
//!
//! Stages 3 to 8 (the two-cell row) needed prefabs put together from several
//! of the title's prefabs, which have no run-time build: they are not
//! offered (`LARP_KEYMAP_ROW_STAGE=3` or more is a warning and stage 0). The
//! code of those steps, described below, stays (other modules call it) and
//! does nothing at stage 2 or less:
//! 3. our rows get a copy of the `GeneralInfo` vtable whose slot 9 (the
//!    binding context's publisher) publishes `Key1/Key2Token`, `Key1/Key2Text`,
//!    `Conflict`, `Key1/Key2Conflict` by the title's setters (`0x239eee0`
//!    bool, `0x23a4330` 64 bits); the label keeps only the action's name;
//! 4. the settings channel's code events (`0x2350ba0`, detoured) take the
//!    cells' `CodeEventOp` hashes: click/Enter on cell 1/2, delete on 1/2;
//! 5. the focused row and cell come from the focused widget (the menu
//!    pointer's look reads it with the title's `0x232f110`), not from the
//!    list's index `+0x1b70` (L4);
//! 6. the menu pointer clicks (left and right) the cell under the cursor,
//!    in place of the "half of the row" rule;
//! 7. "press a key" gives up after 30 s (RDR2's scan time-out);
//! 8. `Key1/Key2Capturing` is published, so the waiting cell flashes
//!    (`settings_menu/animations/input_mapping_flashing`, already loaded by
//!    the settings flow).
//!
//! Every step is a function returning `Result<_, RowError>`; any failure logs
//! `keymap row: step N (<name>) failed: <reason> — page falls back to the
//! current single-column rows` at error level, the stage drops to 0 and the
//! page is rebuilt as before, the title keeps running. Each step's success
//! logs one `keymap row: step N ok ...` line per page opening. Every read of
//! the title's memory goes through `crate::memcheck`; every hook compares
//! build 1.0.2.1's bytes first; writes into the title's objects only after
//! their class is checked, on the thread that builds them. Nothing in a hook
//! may panic (the row's data is computed under `catch_unwind`, never around
//! a call into the title).

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::ffi::c_char;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use larp_game::rbf0::{self, Element, Node};

use crate::namehash::joaat;

const PREFERRED: usize = 0x1_4000_0000;

// ---------------------------------------------------------------------------
// The title's functions and data in build 1.0.2.1.
// ---------------------------------------------------------------------------

/// `0x9df920(&options, &object, bytes, size, name, info)`: loads an object
/// of the parser from memory (`PSIN` -> the PSO path, which has an `int3`;
/// else a `memory:` stream -> `0x9e00c0`). Up to the `PSIN` compare.
const LOAD: usize = 0x009d_f920;
const LOAD_CODE: [u8; 19] = [
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x38, 0x01, 0x00, 0x00, 0x41, 0x81, 0x38, 0x50, 0x53, 0x49, 0x4e,
];
/// The first instructions of `0x9df920`, moved by the detour that keeps
/// the `GeneralInfo` prefab's bytes: `push r14; push rsi; push rdi; push
/// rbx; sub rsp, 0x138` (no branch, no RIP-relative operand).
const LOAD_PROLOGUE: [u8; 12] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x38, 0x01, 0x00, 0x00];
/// `0x3243e0(structure, &{object, ...})`: the parser's post-load of an object
/// (its structure's `+0x7a` bit 2: the delegates `0x324570`/`0x324700`). The
/// `MetaDataStore` runs it from its slot 7 (`0x2221850`: `[block + 0x80]` =
/// the structure, the block's first word = the object) after placing a
/// load; `0x9df920` with the store's flags 6 does not. The 06/12 runs: our
/// copy of `GeneralInfo` loaded without it showed no text, the title's own
/// prefab did.
const POST_LOAD: usize = 0x0032_43e0;
const POST_LOAD_CODE: [u8; 9] = [0x56, 0x57, 0x48, 0x81, 0xec, 0x88, 0x00, 0x00, 0x00];
/// The structure's flags (`+0x7a`, bit 2: has post-load work).
const STRUCT_FLAGS: usize = 0x7a;
/// `0x18e4f70(registry, prefab, &handle)`: puts a prefab in the registry.
const REGISTER: usize = 0x018e_4f70;
/// Up to the first `call` (whose target is relative).
const REGISTER_CODE: [u8; 0x2c] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x28,
    0x8b, 0x6a, 0x58, 0x4c, 0x8b, 0x21, 0x44, 0x8b, 0x71, 0x08, 0x4c, 0x89, 0xc6, 0x48, 0x89, 0xd7,
    0x48, 0x89, 0xcb, 0x4c, 0x89, 0xe1, 0x44, 0x89, 0xf2, 0x41, 0x89, 0xe8,
];
/// `0x225b130(hash)`: the last prefab registered with that `Id` hash.
const FIND: usize = 0x0225_b130;
const FIND_CODE: [u8; 18] = [0x56, 0x48, 0x83, 0xec, 0x20, 0x89, 0xce, 0xe8, 0xb4, 0x03, 0x00, 0x00, 0x48, 0x8b, 0x08, 0x8b, 0x50, 0x08];
/// `0x225b4f0`: returns `[0x74fa580]` (the registry), what `FIND` calls.
const REGISTRY_OF: usize = 0x0225_b4f0;
const REGISTRY_OF_CODE: [u8; 8] = [0x48, 0x8b, 0x05, 0x89, 0xf0, 0x29, 0x05, 0xc3];
const REGISTRY: usize = 0x074f_a580;
/// A prefab's tree and its `Id` hash.
const PREFAB_TREE: usize = 0x18;
const PREFAB_ID_HASH: usize = 0x58;

/// The list's type -> prefab lookup (void, a leaf; `rcx` = map, `edx` =
/// default, `r8` = out, `r9d` = key; the same function `crate::rowprobe`
/// logs in diagnostics builds).
const LOOKUP: usize = 0x0230_eaa0;
/// `push rsi; push rdi; mov [r8], edx; test rcx, rcx` (the `je` after it
/// stays in place: the flags of the `test` survive the jump back).
const LOOKUP_PROLOGUE: [u8; 8] = [0x56, 0x57, 0x41, 0x89, 0x10, 0x48, 0x85, 0xc9];
const LOOKUP_CODE: [u8; 0x30] = [
    0x56, 0x57, 0x41, 0x89, 0x10, 0x48, 0x85, 0xc9, 0x0f, 0x84, 0x97, 0x00, 0x00, 0x00, 0x44, 0x8b,
    0x59, 0x18, 0x45, 0x85, 0xdb, 0x0f, 0x84, 0x87, 0x00, 0x00, 0x00, 0x44, 0x89, 0xce, 0x48, 0x8b,
    0x41, 0x20, 0x45, 0x89, 0xca, 0x41, 0xff, 0xcb, 0x40, 0x80, 0xe6, 0x7f, 0x41, 0xc1, 0xea, 0x07,
];

/// `GeneralInfo`'s vtable; slot 0 frees into the rows' pool, slot 9 is the
/// binding context's publisher (`0x239eec0`: `Enabled`).
const GENERAL_INFO_VTABLE: usize = 0x061c_5fb0;
/// Slots copied: its 10 and what follows it in `.rdata` (a slot the title
/// might reach past 9 reads what it reads today).
const VTABLE_SLOTS: usize = 32;
const SLOT_FREE: usize = 0;
const SLOT_FREE_FN: usize = 0x0239_f170;
const SLOT_PUBLISH: usize = 9;
const PUBLISH_FN: usize = 0x0239_eec0;
const PUBLISH_CODE: [u8; 13] = [0x80, 0x79, 0x38, 0x01, 0x49, 0x89, 0xd0, 0x41, 0xb9, 0xd3, 0x5c, 0x9b, 0x76];
/// The row's other two vtables (interfaces at `+8` and `+0x10`).
const ROW_INTERFACES: [(usize, usize); 2] = [(0x061c_5df0, 8), (0x061c_5e20, 0x10)];
/// `0x239eee0(&stored, u8 value, ctx, hash)`: the bool setter (`0x389260`).
const SET_BOOL: usize = 0x0239_eee0;
const SET_BOOL_CODE: [u8; 21] = [
    0x48, 0x83, 0xec, 0x38, 0x4c, 0x89, 0xc0, 0x4c, 0x8b, 0x05, 0xba, 0x5e, 0xa8, 0x07, 0x88, 0x54, 0x24, 0x37, 0x4d, 0x85, 0xc0,
];
/// `0x23a4330(&stored, u64 value, ctx, hash)`: the 64-bit setter (`0x129d070`).
const SET_U64: usize = 0x023a_4330;
const SET_U64_CODE: [u8; 22] = [
    0x48, 0x83, 0xec, 0x38, 0x4c, 0x89, 0xc0, 0x4c, 0x8b, 0x05, 0x6a, 0x0a, 0xa8, 0x07, 0x48, 0x89, 0x54, 0x24, 0x30, 0x4d,
    0x85, 0xc0,
];
/// The binding manager both setters hand the change to (`[0x9e24da8]`).
const BINDINGS: usize = 0x09e2_4da8;
/// The context the setters push the member's hash on: `+0x10` the path,
/// `+0xd0` its count (what `0x389260` reads and writes).
const CTX_BYTES: usize = 0xd8;

/// The value rows' class (vtable `0x61cadc0`, made inline by `0x23a1050`
/// from the same pool, 0x98 bytes): its slot 2 (`0x23819b0`) gives the
/// parser structure `.data 0x687e900` (`0x217739bb`, 0x98 bytes) whose
/// members have data offsets (`desc + 0x1a + 4i`): `Value` at `+0x68`, then
/// `+0x70`..`+0x90`. `GeneralInfo`'s structure names `Value` with no
/// offset: its rows never show it. The prefab's `TXT_Value` (column 3,
/// right) reads `RawText <- Value`.
const VALUE_STRUCTURE_FN: usize = 0x0238_19b0;
const VALUE_STRUCTURE_FN_CODE: [u8; 8] = [0x48, 0x8b, 0x05, 0x49, 0xcf, 0x4f, 0x04, 0xc3];
const SLOT_STRUCTURE: usize = 2;
const VALUE_FIELD: usize = 0x68;
const VALUE_FIELDS_END: usize = 0x98;
/// The pool element must hold `Value` (`+0x68..+0x70`). 06/12 run: the
/// element is 0x90 (the value rows come from another pool): the members at
/// `+0x70..+0x90` are inside it, the last (`0x3790f4f2`, `+0x90`) is not;
/// only a binding of that member would read it (the `GeneralInfo` prefab
/// binds `Value` and `Converter`, not a member of the value structure),
/// and that read is checked readable at adoption. Nothing writes past the
/// element: our zeroing stops at its end, our setter writes `+0x68` only.
const VALUE_MIN_ELEMENT: usize = VALUE_FIELD + 8;
const F_VALUE: u32 = hash_exact("Value");
/// The rows' pool: its element size (`[0x75277b8] + 8`).
const ROW_POOL: usize = 0x0752_77b8;

/// `LARP_KEYMAP_ROW_VALUE=1` (stage 0 or 1 rows): the page's `GeneralInfo`
/// rows serve `Value` as the value rows do, the two keys on the right.
static VALUE_ROWS: LazyLock<bool> =
    LazyLock::new(|| std::env::var("LARP_KEYMAP_ROW_VALUE").is_ok_and(|v| v.trim() == "1"));
/// Our `GeneralInfo` vtable copy with the value structure (slot 2) and our
/// slot 9 (0 = not installed).
static VALUE_VTABLE: AtomicUsize = AtomicUsize::new(0);
static VALUE_FAILED: AtomicBool = AtomicBool::new(false);

/// The value rows are in force.
pub(crate) fn value_rows() -> bool {
    VALUE_VTABLE.load(Ordering::Acquire) != 0 && !VALUE_FAILED.load(Ordering::Acquire) && stage() < 2
}

fn value_fail(why: String) {
    if !VALUE_FAILED.swap(true, Ordering::AcqRel) {
        tracing::error!("keymap row: value rows failed: {why} — page falls back to the current single-column rows");
        crate::keymapscreen::request_rebuild();
    }
}

/// The value rows' install: the code read and the vtable copy.
fn value_install(base: usize) -> Result<(), String> {
    let checks: [(&str, usize, &[u8]); 3] = [
        ("23819b0 (value rows' structure)", VALUE_STRUCTURE_FN, &VALUE_STRUCTURE_FN_CODE),
        ("23a4330 (64-bit setter)", SET_U64, &SET_U64_CODE),
        ("239eec0 (GeneralInfo slot 9)", PUBLISH_FN, &PUBLISH_CODE),
    ];
    for (what, rva, code) in checks {
        if !bytes_match(base, rva, code) {
            return Err(format!("{what} at {:#x} is not build 1.0.2.1's code", PREFERRED + rva));
        }
    }
    if GENERAL_INFO_VTABLE + VTABLE_SLOTS * 8 > image_size(base) || ROW_POOL + 8 > image_size(base) {
        return Err("the image is too small for build 1.0.2.1".to_owned());
    }
    let mut slots = [0usize; VTABLE_SLOTS];
    for (i, s) in slots.iter_mut().enumerate() {
        // SAFETY: inside the image (checked above).
        *s = unsafe { ((base + GENERAL_INFO_VTABLE + i * 8) as *const usize).read_unaligned() };
    }
    if slots[SLOT_FREE] != base + SLOT_FREE_FN || slots[SLOT_PUBLISH] != base + PUBLISH_FN {
        return Err("GeneralInfo's vtable is not build 1.0.2.1's".to_owned());
    }
    slots[SLOT_STRUCTURE] = base + VALUE_STRUCTURE_FN;
    slots[SLOT_PUBLISH] = value_publish_hook as *const () as usize;
    let copy: &'static mut [usize; VTABLE_SLOTS] = Box::leak(Box::new(slots));
    VALUE_VTABLE.store(copy.as_ptr() as usize, Ordering::Release);
    Ok(())
}

/// A row made by `crate::keymapscreen` (GeneralInfo, UI thread) becomes a
/// value row: its `+0x68..+0x98` zeroed, `+0x68` = our text, the vtable
/// copy. Pool element and class checked first.
///
/// # Safety
/// `row`: title memory (or 0) that no Rust value owns or borrows, of an
/// object alive for the call (on the UI thread), as `crate::memcheck::read`
/// requires.
pub(crate) unsafe fn adopt_value_row(row: usize, index: u32) {
    // SAFETY: `row` as the caller promised (# Safety); every other address
    // is the title's image or an object read out of it, read through
    // `crate::memcheck`'s checked copies.
    unsafe {
        if !value_rows() {
            return;
        }
        let base = base();
        let element = peek::<usize>(base + ROW_POOL).and_then(|pool| peek::<u32>(pool + 8)).unwrap_or(0) as usize;
        if element < VALUE_MIN_ELEMENT {
            value_fail(format!("the rows' pool element is {element:#x} bytes: Value (+0x68..+0x70) does not fit"));
            return;
        }
        let end = element.min(VALUE_FIELDS_END);
        if peek::<usize>(row) != Some(base + GENERAL_INFO_VTABLE)
            || !crate::memcheck::writable(row, end)
            || !readable(row, VALUE_FIELDS_END)
        {
            value_fail(format!("the row {row:#x} is not a writable GeneralInfo (or its last value member +0x90 is not readable)"));
            return;
        }
        let text = std::panic::catch_unwind(|| crate::keymapscreen::value_text(index)).unwrap_or_default();
        let p = interned(&text);
        // SAFETY: a GeneralInfo row of the title's pool (class, element size
        // and writability checked), on the UI thread building it; past its 0x48
        // bytes only the element's own room (the value rows' fields).
        {
            std::ptr::write_bytes((row + VALUE_FIELD) as *mut u8, 0, end - VALUE_FIELD);
            ((row + VALUE_FIELD) as *mut u64).write(p);
            (row as *mut usize).write(VALUE_VTABLE.load(Ordering::Acquire));
        }
        static LINES: AtomicU64 = AtomicU64::new(0);
        if LINES.fetch_add(1, Ordering::Relaxed) < 3 {
            tracing::info!(row = format_args!("{row:#x}"), index, element, text = %text, "keymap row: value row made (structure 0x23819b0, Value at +0x68)");
        }
    }
}

/// Our value rows' slot 9: the title's (`Enabled`), then `Value` with its
/// own field, so a change is seen by the binding.
unsafe extern "C" fn value_publish_hook(row: usize, ctx: usize) -> u64 {
    // SAFETY: the title's own arguments of this call (or the caller's promise)
    // and objects read out of them or of its image, read through
    // `crate::memcheck`'s checked copies, on the title's thread.
    unsafe {
        let base = base();
        // SAFETY: GeneralInfo's own slot 9 (bytes compared at install) with the
        // title's arguments.
        let r = std::mem::transmute::<usize, PublishFn>(base + PUBLISH_FN)(row, ctx);
        if !value_rows() || IN_PUBLISH.with(Cell::get) || peek::<usize>(row) != Some(VALUE_VTABLE.load(Ordering::Acquire)) {
            return r;
        }
        let Some(index) = crate::keymapscreen::row_of(row) else { return r };
        if ctx == 0 || !crate::memcheck::writable(ctx, CTX_BYTES) || peek::<usize>(base + BINDINGS).unwrap_or(0) == 0 {
            return r;
        }
        let Ok(text) = std::panic::catch_unwind(|| crate::keymapscreen::value_text(index)) else { return r };
        let p = interned(&text);
        IN_PUBLISH.with(|c| c.set(true));
        // SAFETY: the title's 64-bit setter with the row's own Value field (a
        // value row of ours, class checked) and the context its slot 9 got.
        std::mem::transmute::<usize, SetU64Fn>(base + SET_U64)((row + VALUE_FIELD) as *mut u64, p, ctx, F_VALUE);
        IN_PUBLISH.with(|c| c.set(false));
        r
    }
}

/// The `SETTINGS` channel's code events (`rcx` = screen, `rdx` = event).
const EVENTS: usize = 0x0235_0ba0;
/// `push rsi; push rdi; push rbx; sub rsp, 0x50`.
const EVENTS_PROLOGUE: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x50];
const EVENTS_CODE: [u8; 21] = [
    0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x50, 0x48, 0x8d, 0x5c, 0x24, 0x44, 0x48, 0x89, 0xce, 0x48, 0x89, 0xd7, 0x48, 0x89, 0xd9,
];
/// The type ids the handler asks the event for (each function writes one):
/// must be, must not be, must be.
const EVENT_TYPES: [(usize, [u8; 7]); 3] = [
    (0x023c_1ab0, [0xc7, 0x01, 0x1e, 0x67, 0x5f, 0x3d, 0xc3]),
    (0x0239_7c00, [0xc7, 0x01, 0xea, 0x03, 0xf2, 0xcd, 0xc3]),
    (0x0239_0ca0, [0xc7, 0x01, 0xd1, 0x90, 0x69, 0xff, 0xc3]),
];
const EVENT_IS: u32 = 0x3d5f_671e;
const EVENT_IS_NOT: u32 = 0xcdf2_03ea;
const EVENT_IS_CODE: u32 = 0xff69_90d1;
/// `0x237a0b0`: the event data's type id is read from `[0x6885768]`.
const EVENT_DATA_TYPE_FN: usize = 0x0237_a0b0;
const EVENT_DATA_TYPE_FN_CODE: [u8; 9] = [0x8b, 0x05, 0xb2, 0xb6, 0x50, 0x04, 0x89, 0x01, 0xc3];
const EVENT_DATA_TYPE: usize = 0x0688_5768;
/// `event[3]` is its data; the data's vtable `+0x50` reads a member
/// (`&out, 4, type 0xb (hash), &{7, 0xff01}`), as the handler does.
const EVENT_DATA: usize = 0x18;
const DATA_READ_SLOT: usize = 0x50;

/// Widgets: parent, name hash, children (count, array).
const WIDGET_PARENT: usize = 0x70;
const WIDGET_NAME: usize = 0x134;
const WIDGET_CHILD_COUNT: usize = 0x16c;
const WIDGET_CHILDREN: usize = 0x170;
/// How far into a list item a pointer to its row is looked for (as
/// `crate::menupointer::keymap_row_of`).
const ITEM_SCAN: usize = 0x240;

/// A settings row's type (the list's dictionary key) and `GeneralInfo`'s.
const ROW_TYPE: usize = 0x34;
const TYPE_GENERAL_INFO: u32 = 0x19dc_391b;

// ---------------------------------------------------------------------------
// Names and hashes.
// ---------------------------------------------------------------------------

/// joaat as written (the binding names and the dictionary keys keep case).
pub(crate) const fn hash_exact(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let mut h: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        h = h.wrapping_add(bytes[i] as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// The rows' type (the list's dictionary key).
pub(crate) const TYPE_ROW: u32 = hash_exact("LarpKeymapRow");

const F_CONFLICT: u32 = hash_exact("Conflict");
const F_TOKEN: [u32; 2] = [hash_exact("Key1Token"), hash_exact("Key2Token")];
const F_TEXT: [u32; 2] = [hash_exact("Key1Text"), hash_exact("Key2Text")];
const F_KEY_CONFLICT: [u32; 2] = [hash_exact("Key1Conflict"), hash_exact("Key2Conflict")];
const F_CAPTURING: [u32; 2] = [hash_exact("Key1Capturing"), hash_exact("Key2Capturing")];

/// The cells' `CodeEventOp` hashes (`uiGenericEventData_HashString`).
const EVENT_CELL: [u32; 2] = [joaat("larp_keymap_cell_1"), joaat("larp_keymap_cell_2")];
const EVENT_CLEAR: [u32; 2] = [joaat("larp_keymap_clear_1"), joaat("larp_keymap_clear_2")];

/// The cells' widget names (as written in the prefab, and lowered).
const CELL_NAMES: [[u32; 2]; 2] = [
    [hash_exact("CELL_1"), joaat("CELL_1")],
    [hash_exact("CELL_2"), joaat("CELL_2")],
];
const STACK_NAMES: [u32; 2] = [hash_exact("STACK_Cells"), joaat("STACK_Cells")];

// ---------------------------------------------------------------------------
// Our prefabs, built from the title's own `GeneralInfo`.
// ---------------------------------------------------------------------------

/// The title's own `GeneralInfo` prefab (entry `000894`): its `Id` as
/// written, and its hash.
const GENERAL_INFO_ID: &str = "settings_menu/controls/list_items/settings_list_item_value";
const GENERAL_INFO_PREFAB: u32 = joaat(GENERAL_INFO_ID);
/// The prefab documents the title's parser takes are smaller than this.
const MOST_PREFAB_BYTES: usize = 0x2_0000;

struct Prefab {
    file: &'static str,
    id: &'static str,
    /// Our document from the title's (`Err`: not the document expected,
    /// and the check that said so).
    build: fn(&Element) -> Result<Element, String>,
}

const P_COPY: usize = 0;
const P_ROW_DESC: usize = 1;

/// Our prefabs: the copy of `GeneralInfo` with an `Id` of ours (stage 2),
/// and the one whose value column shows the row's `Description`
/// (`LARP_KEYMAP_ROW_DESC=1`). Their ids are the ones the prefab files
/// shipped before had (same hashes, same documents byte for byte).
const PREFABS: [Prefab; 2] = [
    Prefab { file: "larp_generalinfo_copia", id: "larp/keymap/larp_generalinfo_copia", build: patch_copy },
    Prefab { file: "larp_keymap_valor", id: "larp/keymap/larp_keymap_valor", build: patch_desc },
];

/// The element named `name` (its `Name` child) anywhere under `e`.
fn named_mut<'a>(e: &'a mut Element, name: &str) -> Option<&'a mut Element> {
    if e.child("Name").and_then(Element::text_str) == Some(name) {
        return Some(e);
    }
    e.children.iter_mut().find_map(|c| match c {
        Node::Element(c) => named_mut(c, name),
        _ => None,
    })
}

/// The root of a prefab document.
const PREFAB_ROOT: &str = "rage__fwuiPrefab";

/// The title's document with our `Id` (`<Id>`, the root's child).
fn with_id(title: &Element, id: &str) -> Result<Element, String> {
    let found = title.child("Id").and_then(Element::text_str);
    if title.name != PREFAB_ROOT || found != Some(GENERAL_INFO_ID) {
        return Err(format!("the root is <{}> with Id {found:?}, not <{PREFAB_ROOT}> with Id {GENERAL_INFO_ID:?}", title.name));
    }
    let mut ours = title.clone();
    *ours.child_mut("Id").ok_or("no <Id> to replace")? = Element::with_text("Id", id);
    Ok(ours)
}

/// `larp_generalinfo_copia`: the title's `GeneralInfo` with our `Id` only.
fn patch_copy(title: &Element) -> Result<Element, String> {
    with_id(title, PREFABS[P_COPY].id)
}

/// `larp_keymap_valor`: the title's `GeneralInfo` with our `Id`, and its
/// value column (`TXT_Value`, column 3, right) bound to the row's
/// `Description` as rich text (icon tokens drawn), no converter: of its two
/// links (`BindingSet.LinkRequests.1.ConversionID <- Converter`, `RawText <-
/// Value`) the first is kept with its member `Text` and its source
/// `Description` (still `OPTIONAL_LINK`), the second goes, and
/// `IsRichText = True` is added last.
fn patch_desc(title: &Element) -> Result<Element, String> {
    let mut ours = with_id(title, PREFABS[P_ROW_DESC].id)?;
    let value = named_mut(&mut ours, "TXT_Value").ok_or("no element named TXT_Value")?;
    let links = value
        .child_mut("BindingSet")
        .and_then(|b| b.child_mut("LinkRequests"))
        .ok_or("TXT_Value has no BindingSet/LinkRequests")?;
    if links.children.len() != 2 {
        return Err(format!("TXT_Value has {} LinkRequests nodes, not 2", links.children.len()));
    }
    links.children.truncate(1);
    let Node::Element(link) = &mut links.children[0] else { return Err("TXT_Value's first link is not an element".to_owned()) };
    let member = link
        .child_mut("MemberPath")
        .and_then(|m| m.child_mut("Path"))
        .ok_or("TXT_Value's first link has no MemberPath/Path")?;
    if member.text_str() != Some("BindingSet.LinkRequests.1.ConversionID") {
        return Err(format!("TXT_Value's first link's member is {:?}, not BindingSet.LinkRequests.1.ConversionID", member.text_str()));
    }
    *member = Element::with_text("Path", "Text");
    let source = link
        .child_mut("BindingSetup")
        .and_then(|s| s.child_mut("Path"))
        .ok_or("TXT_Value's first link has no BindingSetup/Path")?;
    if source.text_str() != Some("Converter") {
        return Err(format!("TXT_Value's first link's source is {:?}, not Converter", source.text_str()));
    }
    *source = Element::with_text("Path", "Description");
    if value.children.iter().any(|n| n.name() == "IsRichText") {
        return Err("TXT_Value already has IsRichText".to_owned());
    }
    value.children.push(Node::Bool("IsRichText".into(), true));
    Ok(ours)
}

/// The bytes of the title's `GeneralInfo` prefab, kept by [`load_hook`]
/// when its `MetaDataStore` hands them to the parser.
static CAPTURED: Mutex<Option<Vec<u8>>> = Mutex::new(None);

/// What [`load_hook`] kept (`None`: the title has not loaded it yet).
fn captured() -> Option<Vec<u8>> {
    CAPTURED.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The first bytes of the title's `GeneralInfo` document, up to its `Id`'s
/// text: the header, the root `rage__fwuiPrefab` (name 0, no attribute),
/// its first child `Id` (name 1, no attribute), and the `Id`'s text with
/// its NUL. A prefab's document is laid out so up to its `Id` (a name gets
/// its index where it first appears). A document that only names the
/// prefab does not start so: the `settings_flow` flow block (entry
/// `001106`, 22,424 bytes, root `rage__fwuiFlowBlock`) lists it among its
/// streaming dependencies and is loaded first; the `..._value_link` prefab
/// (`000752`) has an `Id` that begins with it (the length and the NUL
/// tell them apart).
fn general_info_head() -> Vec<u8> {
    let id_len = u32::try_from(GENERAL_INFO_ID.len() + 1).unwrap_or(u32::MAX);
    let mut h = Vec::with_capacity(0x34 + GENERAL_INFO_ID.len() + 1);
    h.extend_from_slice(b"RBF0\xfb\xff\x01\x00");
    h.extend_from_slice(&0u16.to_le_bytes());
    h.extend_from_slice(&u16::try_from(PREFAB_ROOT.len()).unwrap_or(u16::MAX).to_le_bytes());
    h.extend_from_slice(PREFAB_ROOT.as_bytes());
    h.extend_from_slice(&[0; 6]);
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&2u16.to_le_bytes());
    h.extend_from_slice(b"Id");
    h.extend_from_slice(&[0; 6]);
    h.extend_from_slice(&0xfffdu16.to_le_bytes());
    h.extend_from_slice(&id_len.to_le_bytes());
    h.extend_from_slice(GENERAL_INFO_ID.as_bytes());
    h.push(0);
    h
}

static GENERAL_INFO_HEAD: LazyLock<Vec<u8>> = LazyLock::new(general_info_head);

/// Whether `bytes` is the RBF0 document of the title's `GeneralInfo`
/// prefab (its root's `Id` is `GENERAL_INFO_ID`), not one that names it.
fn is_general_info(bytes: &[u8]) -> bool {
    bytes.starts_with(&GENERAL_INFO_HEAD)
}

static ORIGINAL_LOAD: AtomicUsize = AtomicUsize::new(0);

/// What [`load_hook`] saw before it kept the document: loads, RBF0 ones,
/// and the RBF0 ones that name the prefab without being it.
static LOADS_SEEN: AtomicU64 = AtomicU64::new(0);
static RBF0_SEEN: AtomicU64 = AtomicU64::new(0);

/// In place of `0x9df920`: keeps a copy of the `GeneralInfo` document the
/// title loads (once), then the title's load. Only the document's first
/// bytes are read until they are `GeneralInfo`'s ([`is_general_info`]).
unsafe extern "C" fn load_hook(options: *const LoadOptions, out: *mut usize, bytes: *const u8, size: i32, name: *const c_char, info: *mut u8) {
    let len = usize::try_from(size).unwrap_or(0);
    let head_len = GENERAL_INFO_HEAD.len();
    if !bytes.is_null() && (head_len..MOST_PREFAB_BYTES).contains(&len) && CAPTURED.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
        LOADS_SEEN.fetch_add(1, Ordering::Relaxed);
        let mut head = vec![0u8; head_len];
        // SAFETY: the buffer the title's `MetaDataStore` hands its parser for
        // this call (title memory no Rust value owns or borrows, alive until
        // the call returns, which is after this read); `head` is ours.
        let read = unsafe { crate::memcheck::read_bytes(bytes as usize, &mut head) };
        if read && head.starts_with(b"RBF0") {
            RBF0_SEEN.fetch_add(1, Ordering::Relaxed);
        }
        if read && is_general_info(&head) {
            let mut copy = vec![0u8; len];
            // SAFETY: as above, the whole buffer of this call; `copy` is ours.
            let read = unsafe { crate::memcheck::read_bytes(bytes as usize, &mut copy) };
            if read && is_general_info(&copy) {
                tracing::info!(bytes = len, "keymap row: the title's GeneralInfo prefab kept (its parser's load 0x9df920): our prefabs are built from it");
                *CAPTURED.lock().unwrap_or_else(|e| e.into_inner()) = Some(copy);
            }
        }
    }
    let original = ORIGINAL_LOAD.load(Ordering::Acquire);
    // SAFETY: the detour stored the copy before the hook could be reached;
    // the title's own arguments.
    unsafe { std::mem::transmute::<usize, LoadFn>(original)(options, out, bytes, size, name, info) }
}

/// Our prefab `index` as an RBF0 document, from the title's `GeneralInfo`
/// document `title` (pure: the offline test runs it on the title's file).
fn built_from(title: &[u8], index: usize) -> Result<Vec<u8>, RowError> {
    let p = &PREFABS[index];
    let doc = rbf0::decode(title).map_err(|e| RowError::new(1, format!("the title's GeneralInfo prefab is not RBF0 as expected: {e}")))?;
    let ours = (p.build)(&doc)
        .map_err(|why| RowError::new(1, format!("{}: the title's GeneralInfo prefab is not laid out as expected (the patch was not applied): {why}", p.file)))?;
    rbf0::encode(&ours).ok_or_else(|| RowError::new(1, format!("{}: could not be written", p.file)))
}

/// Our prefab `index` as an RBF0 document, from the kept `GeneralInfo`.
fn built(index: usize) -> Result<Vec<u8>, RowError> {
    let title = captured().ok_or_else(|| {
        RowError::new(
            1,
            format!(
                "the title has not loaded its GeneralInfo prefab yet (0x9df920 never saw it: {} loads, {} of them RBF0)",
                LOADS_SEEN.load(Ordering::Relaxed),
                RBF0_SEEN.load(Ordering::Relaxed)
            ),
        )
    })?;
    built_from(&title, index).inspect_err(|e| report_capture(&title, e))
}

/// The data folder (`LARP_DATA_DIR`, else `%LOCALAPPDATA%\larp\data`),
/// never the game's folder.
fn data_dir() -> Option<std::path::PathBuf> {
    if let Some(d) = std::env::var_os("LARP_DATA_DIR").filter(|d| !d.is_empty()) {
        return Some(std::path::PathBuf::from(d));
    }
    std::env::var_os("LOCALAPPDATA").map(|d| std::path::PathBuf::from(d).join("larp").join("data"))
}

/// The kept document did not take a patch: once per session, the document
/// goes to `<data>\keymaprow-generalinfo-<len>.bin` and the log gets its
/// first 64 bytes, its root and `Id`, and the check that failed (`e`).
fn report_capture(title: &[u8], e: &RowError) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::AcqRel) {
        return;
    }
    let head = title.iter().take(64).map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ");
    let (root, id) = match rbf0::decode(title) {
        Ok(doc) => (doc.name.clone(), doc.child("Id").and_then(Element::text_str).map(str::to_owned)),
        Err(why) => (format!("(not decoded: {why})"), None),
    };
    let saved = match data_dir() {
        Some(dir) => {
            let file = dir.join(format!("keymaprow-generalinfo-{}.bin", title.len()));
            match std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, title)) {
                Ok(()) => format!("written to {}", file.display()),
                Err(why) => format!("not written to {}: {why}", file.display()),
            }
        }
        None => "not written (no LARP_DATA_DIR nor LOCALAPPDATA)".to_owned(),
    };
    tracing::error!(
        bytes = title.len(),
        root = %root,
        id = ?id,
        head = %head,
        "keymap row: the kept GeneralInfo document did not take the patch ({e}); the document is {saved}"
    );
}

/// `LARP_KEYMAP_ROW_ORIGINAL=1` at stage 2: the row type gets the title's
/// own `GeneralInfo` prefab, not our loaded copy (tells the lookup from our
/// load: the 06/12 run showed no text with the copy).
static ORIGINAL: LazyLock<bool> =
    LazyLock::new(|| std::env::var("LARP_KEYMAP_ROW_ORIGINAL").is_ok_and(|v| v.trim() == "1"));

/// `LARP_KEYMAP_ROW_DESC=1` at stage 2: the rows get `larp_keymap_valor`,
/// the keys in the row's `Description` shown on the right.
static DESC_VALUE: LazyLock<bool> =
    LazyLock::new(|| std::env::var("LARP_KEYMAP_ROW_DESC").is_ok_and(|v| v.trim() == "1"));

/// The keys are the rows' `Description` (shown on the right).
pub(crate) fn desc_value() -> bool {
    stage() == 2 && *DESC_VALUE && !*ORIGINAL
}

/// The stage-3 sources test (cells reading `Value` / `Description`): its
/// prefab had no run-time build and stage 3 is not offered, so never.
pub(crate) fn sources_test() -> bool {
    false
}

const STEP_NAMES: [&str; 9] = [
    "",
    "load and register the prefabs",
    "row type -> our prefab (0x230eaa0)",
    "fields published (vtable copy, slot 9)",
    "cell events (0x2350ba0)",
    "focused cell from the focused widget",
    "mouse on the cell under the cursor",
    "30 s capture time-out",
    "capturing cell flashes",
];

/// How long the checks of steps 2, 3 and 5 wait for the title after the
/// page shows its rows.
const CHECK_AFTER: Duration = Duration::from_millis(2_000);
/// "Press a key" gives up after this long (RDR2's `StateInputMappingScan`).
pub(crate) const CAPTURE_TIMEOUT: Duration = Duration::from_secs(30);

// ---------------------------------------------------------------------------
// Errors.
// ---------------------------------------------------------------------------

/// A step that could not be done, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RowError {
    pub step: u8,
    pub reason: String,
}

impl RowError {
    fn new(step: u8, reason: impl Into<String>) -> Self {
        Self { step, reason: reason.into() }
    }
}

impl std::fmt::Display for RowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = STEP_NAMES.get(usize::from(self.step)).copied().unwrap_or("?");
        write!(f, "step {} ({name}) failed: {}", self.step, self.reason)
    }
}

/// The step that failed (0 = none): the page is back to the current rows.
static FAILED: AtomicU8 = AtomicU8::new(0);

/// Logs the failure (the first only; later ones at debug), drops the stage
/// to 0 and asks the page to be built again in the current layout.
fn fail(e: &RowError) {
    if FAILED.compare_exchange(0, e.step.max(1), Ordering::AcqRel, Ordering::Acquire).is_ok() {
        tracing::error!("keymap row: {e} — page falls back to the current single-column rows");
        crate::keymapscreen::request_rebuild();
    } else {
        tracing::debug!("keymap row: {e} (already back to the current rows)");
    }
}

/// One `keymap row: step N ok ...` line per page opening.
fn ok_once(step: u8, line: impl FnOnce() -> String) {
    let first = SAID_OK.lock().unwrap_or_else(|e| e.into_inner()).insert(step);
    if first {
        tracing::info!("keymap row: step {step} ok: {}", line());
    }
}

static SAID_OK: LazyLock<Mutex<HashSet<u8>>> = LazyLock::new(Default::default);

// ---------------------------------------------------------------------------
// The stage.
// ---------------------------------------------------------------------------

fn parse_stage(v: Option<&str>) -> Result<u8, String> {
    match v.map(str::trim) {
        None | Some("") => Ok(0),
        Some(s) => match s.parse::<u8>() {
            Ok(n) if n <= 2 => Ok(n),
            _ => Err(format!("LARP_KEYMAP_ROW_STAGE={s:?} is not 0..2")),
        },
    }
}

static CONFIGURED: LazyLock<u8> = LazyLock::new(|| {
    match parse_stage(std::env::var("LARP_KEYMAP_ROW_STAGE").ok().as_deref()) {
        Ok(n) => n,
        Err(why) => {
            tracing::warn!("keymap row: {why}: stage 0 (the current rows)");
            0
        }
    }
});

/// `LARP_KEYMAP_ROW_NAMES=1`: the key's name beside its icon too (a test aid
/// for "does the cell's `UIIcon` draw our icon numbers").
static NAMES_TOO: LazyLock<bool> =
    LazyLock::new(|| std::env::var("LARP_KEYMAP_ROW_NAMES").is_ok_and(|v| v.trim() == "1"));

pub(crate) fn names_too() -> bool {
    *NAMES_TOO
}

/// Installed (the page's module is on and the hooks asked by the stage are in).
static INSTALLED: AtomicBool = AtomicBool::new(false);
static BASE: AtomicUsize = AtomicUsize::new(0);

/// The stage in force: the one asked, or 0 when not installed or a step failed.
pub(crate) fn stage() -> u8 {
    if !INSTALLED.load(Ordering::Acquire) || FAILED.load(Ordering::Acquire) != 0 {
        return 0;
    }
    *CONFIGURED
}

fn base() -> usize {
    BASE.load(Ordering::Acquire)
}

fn image_size(base: usize) -> usize {
    // SAFETY: a mapped image keeps its headers.
    unsafe {
        let nt = base + ((base + 0x3c) as *const u32).read_unaligned() as usize;
        ((nt + 0x50) as *const u32).read_unaligned() as usize
    }
}

fn bytes_match(base: usize, rva: usize, expected: &[u8]) -> bool {
    if rva.saturating_add(expected.len()) > image_size(base) {
        return false;
    }
    // SAFETY: inside the mapped image, whose headers gave its size.
    unsafe { std::slice::from_raw_parts((base + rva) as *const u8, expected.len()) == expected }
}

fn in_image(at: usize) -> bool {
    let base = base();
    base != 0 && at >= base && at < base + image_size(base)
}

/// # Safety
/// `at`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn peek<T: crate::memcheck::Plain>(at: usize) -> Option<T> {
    // SAFETY: `at` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        crate::memcheck::read::<T>(at)
    }
}

// ---------------------------------------------------------------------------
// Install (from `crate::keymapscreen::install`, its hooks placed).
// ---------------------------------------------------------------------------

static ORIGINAL_LOOKUP: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_EVENTS: AtomicUsize = AtomicUsize::new(0);
/// Our copy of the `GeneralInfo` vtable (step 3).
static VTABLE_COPY: AtomicUsize = AtomicUsize::new(0);

/// Whether this module took the list's lookup `0x230eaa0` (then
/// `crate::rowprobe` logs through [`lookup_hook`] instead of its own detour).
pub(crate) fn owns_lookup() -> bool {
    ORIGINAL_LOOKUP.load(Ordering::Acquire) != 0
}

/// Step 1's install part: the functions it calls are build 1.0.2.1's.
fn step1_install(base: usize) -> Result<(), RowError> {
    let checks: [(&str, usize, &[u8]); 5] = [
        ("9df920 (load from memory)", LOAD, &LOAD_CODE),
        ("3243e0 (the parser's post-load)", POST_LOAD, &POST_LOAD_CODE),
        ("18e4f70 (register a prefab)", REGISTER, &REGISTER_CODE),
        ("225b130 (find a prefab)", FIND, &FIND_CODE),
        ("225b4f0 (the registry)", REGISTRY_OF, &REGISTRY_OF_CODE),
    ];
    for (what, rva, code) in checks {
        if !bytes_match(base, rva, code) {
            return Err(RowError::new(1, format!("{what} at {:#x} is not build 1.0.2.1's code", PREFERRED + rva)));
        }
    }
    if REGISTRY + 8 > image_size(base) || EVENT_DATA_TYPE + 4 > image_size(base) || BINDINGS + 8 > image_size(base) {
        return Err(RowError::new(1, "the image is too small for build 1.0.2.1"));
    }
    // The detour that keeps the title's GeneralInfo prefab (whole
    // instructions without branches or RIP-relative operands; no other
    // module detours 0x9df920).
    // SAFETY: the caller's promise (no title thread yet).
    unsafe { larp_loader::detour(base + LOAD, &LOAD_PROLOGUE, &[], load_hook as *const () as usize, &ORIGINAL_LOAD) }
        .map_err(|e| RowError::new(1, format!("0x9df920 not detoured: {e}")))
}

/// Step 2's install part: the lookup detoured.
fn step2_install(base: usize) -> Result<(), RowError> {
    if !bytes_match(base, LOOKUP, &LOOKUP_CODE) {
        return Err(RowError::new(2, format!("0x230eaa0 at {:#x} is not build 1.0.2.1's code", PREFERRED + LOOKUP)));
    }
    // SAFETY: the caller's promise (no title thread yet); whole instructions
    // without branches or RIP-relative operands (`crate::rowprobe`).
    unsafe {
        larp_loader::detour(
            base + LOOKUP,
            &LOOKUP_PROLOGUE,
            &[],
            lookup_hook as *const () as usize,
            &ORIGINAL_LOOKUP,
        )
    }
    .map_err(|e| RowError::new(2, format!("0x230eaa0 not detoured: {e}")))
}

/// Step 3's install part: the setters' code and the vtable copy.
fn step3_install(base: usize) -> Result<(), RowError> {
    let checks: [(&str, usize, &[u8]); 3] = [
        ("239eee0 (bool setter)", SET_BOOL, &SET_BOOL_CODE),
        ("23a4330 (64-bit setter)", SET_U64, &SET_U64_CODE),
        ("239eec0 (GeneralInfo slot 9)", PUBLISH_FN, &PUBLISH_CODE),
    ];
    for (what, rva, code) in checks {
        if !bytes_match(base, rva, code) {
            return Err(RowError::new(3, format!("{what} at {:#x} is not build 1.0.2.1's code", PREFERRED + rva)));
        }
    }
    if GENERAL_INFO_VTABLE + VTABLE_SLOTS * 8 > image_size(base) {
        return Err(RowError::new(3, "the image is too small for the GeneralInfo vtable"));
    }
    let mut slots = [0usize; VTABLE_SLOTS];
    for (i, s) in slots.iter_mut().enumerate() {
        // SAFETY: inside the image (checked above).
        *s = unsafe { ((base + GENERAL_INFO_VTABLE + i * 8) as *const usize).read_unaligned() };
    }
    if slots[SLOT_FREE] != base + SLOT_FREE_FN || slots[SLOT_PUBLISH] != base + PUBLISH_FN {
        return Err(RowError::new(
            3,
            format!(
                "GeneralInfo's vtable is not build 1.0.2.1's (slot 0 {:#x}, slot 9 {:#x})",
                slots[SLOT_FREE].wrapping_sub(base),
                slots[SLOT_PUBLISH].wrapping_sub(base)
            ),
        ));
    }
    // Slot 0 stays the title's (it frees the row into the pool it came
    // from); only slot 9 is ours.
    slots[SLOT_PUBLISH] = publish_hook as *const () as usize;
    let copy: &'static mut [usize; VTABLE_SLOTS] = Box::leak(Box::new(slots));
    VTABLE_COPY.store(copy.as_ptr() as usize, Ordering::Release);
    Ok(())
}

/// Step 4's install part: the event handler detoured, its type helpers checked.
fn step4_install(base: usize) -> Result<(), RowError> {
    if !bytes_match(base, EVENTS, &EVENTS_CODE) {
        return Err(RowError::new(4, format!("0x2350ba0 at {:#x} is not build 1.0.2.1's code", PREFERRED + EVENTS)));
    }
    for (rva, code) in EVENT_TYPES {
        if !bytes_match(base, rva, &code) {
            return Err(RowError::new(4, format!("the type id helper {:#x} is not build 1.0.2.1's code", PREFERRED + rva)));
        }
    }
    if !bytes_match(base, EVENT_DATA_TYPE_FN, &EVENT_DATA_TYPE_FN_CODE) {
        return Err(RowError::new(4, "the event data's type id helper 0x237a0b0 is not build 1.0.2.1's code"));
    }
    // SAFETY: the caller's promise; whole instructions without branches or
    // RIP-relative operands.
    unsafe { larp_loader::detour(base + EVENTS, &EVENTS_PROLOGUE, &[], events_hook as *const () as usize, &ORIGINAL_EVENTS) }
        .map_err(|e| RowError::new(4, format!("0x2350ba0 not detoured: {e}")))
}

/// Places what the stage asks (`LARP_KEYMAP_ROW_STAGE`), after the page's own
/// hooks. Any check that fails is that step's failure: stage 0.
///
/// # Safety
/// `base` is the mapped title image and no title thread runs yet.
pub(crate) unsafe fn install(base: usize) {
    // The base also at stage 0: `row_behind` serves the menu pointer.
    BASE.store(base, Ordering::Release);
    if *VALUE_ROWS {
        match value_install(base) {
            Ok(()) => tracing::info!("keymap row: value rows installed (LARP_KEYMAP_ROW_VALUE=1): the keys in the row's Value (column 3, right)"),
            Err(why) => value_fail(why),
        }
    }
    let asked = *CONFIGURED;
    if asked == 0 {
        return;
    }
    LazyLock::force(&NAMES_TOO);
    LazyLock::force(&ORIGINAL);
    LazyLock::force(&DESC_VALUE);
    let mut placed = Vec::new();
    let run = |step: u8, f: fn(usize) -> Result<(), RowError>, placed: &mut Vec<u8>| -> Result<(), RowError> {
        if asked >= step {
            f(base)?;
            placed.push(step);
        }
        Ok(())
    };
    let result = run(1, step1_install, &mut placed)
        .and_then(|()| run(2, step2_install, &mut placed))
        .and_then(|()| run(3, step3_install, &mut placed))
        .and_then(|()| run(4, step4_install, &mut placed));
    if let Err(e) = result {
        // Nothing of ours is in the title's objects yet: the hooks already
        // placed only pass through at stage 0.
        INSTALLED.store(true, Ordering::Release);
        fail(&e);
        return;
    }
    if asked >= 5 && !crate::menupointer::installed() {
        INSTALLED.store(true, Ordering::Release);
        fail(&RowError::new(5, "the menu pointer is off (LARP_MENU_POINTER=0 or no LARP_MENU_CURSOR=1): nothing reads the focused widget"));
        return;
    }
    INSTALLED.store(true, Ordering::Release);
    tracing::info!(
        stage = asked,
        hooks = ?placed,
        lookup = owns_lookup(),
        events = ORIGINAL_EVENTS.load(Ordering::Acquire) != 0,
        vtable_copy = VTABLE_COPY.load(Ordering::Acquire) != 0,
        names_too = *NAMES_TOO,
        original = *ORIGINAL,
        desc_value = *DESC_VALUE,
        "keymap row: installed (LARP_KEYMAP_ROW_STAGE): the page runs the steps up to this one"
    );
}

// ---------------------------------------------------------------------------
// Step 1: load and register the prefabs (UI thread, at the page's opening).
// ---------------------------------------------------------------------------

/// `MetaDataStore`'s options for a load (`0x2221bb0` for its store):
/// no expected type, flags 6, not a resource, mode 1.
#[repr(C)]
struct LoadOptions {
    kind: u64,
    flags: u32,
    raw: u32,
    mode: u32,
    pad: u32,
}

type LoadFn = unsafe extern "C" fn(*const LoadOptions, *mut usize, *const u8, i32, *const c_char, *mut u8);
type RegisterFn = unsafe extern "C" fn(usize, usize, *mut u32) -> u64;
type FindFn = unsafe extern "C" fn(u32) -> usize;
type PostLoadFn = unsafe extern "C" fn(usize, *const u64);

/// 0 = not tried, 1 = loaded and registered, 2 = failed.
static LOADED: AtomicU8 = AtomicU8::new(0);
/// Our prefabs' objects (kept for the session: the registry holds them).
static OBJECTS: Mutex<[usize; PREFABS.len()]> = Mutex::new([0; PREFABS.len()]);

fn step1_load_and_register() -> Result<[usize; PREFABS.len()], RowError> {
    // SAFETY: every address here is the title's image or an object read out
    // of it (its globals, its live UI objects), read through
    // `crate::memcheck`'s checked copies; no Rust value owns that memory.
    unsafe {
        let base = base();
        if base == 0 {
            return Err(RowError::new(1, "not installed"));
        }
        let registry = peek::<usize>(base + REGISTRY).unwrap_or(0);
        if registry == 0 || !readable(registry, 0x10) {
            return Err(RowError::new(1, "the prefab registry [0x74fa580] is not made yet"));
        }
        // SAFETY: the title's functions (bytes compared at install).
        let (load, register, find) = {
            (
                std::mem::transmute::<usize, LoadFn>(base + LOAD),
                std::mem::transmute::<usize, RegisterFn>(base + REGISTER),
                std::mem::transmute::<usize, FindFn>(base + FIND),
            )
        };
        let mut objects = [0usize; PREFABS.len()];
        for (i, p) in PREFABS.iter().enumerate() {
            let id = joaat(p.id);
            // SAFETY: the registry's lookup, on the UI thread.
            let already = find(id);
            if already != 0 {
                objects[i] = already;
                continue;
            }
            let bytes = built(i)?;
            let len = i32::try_from(bytes.len()).map_err(|_| RowError::new(1, format!("{} is too big", p.file)))?;
            let options = LoadOptions { kind: 0, flags: 6, raw: 1, mode: 1, pad: 0 };
            let mut info = [0u64; 0x20];
            let mut structure = 0usize;
            let mut name = p.file.as_bytes().to_vec();
            name.push(0);
            // SAFETY: the title's memory load as its `MetaDataStore` calls it
            // (`0x2221460`), on a title thread with its parser ready (the
            // settings screen is up); the bytes are RBF0 (built by
            // `larp_game::rbf0`, never `PSIN`), ours and alive for the call;
            // the info block is bigger than the parser writes (`+0x7e`).
            {
                load(&options, &mut structure, bytes.as_ptr(), len, name.as_ptr().cast(), info.as_mut_ptr().cast());
            }
            // `0x9e00c0` (stage-3 run, 06/12: "+0x18 = 0" was read on this):
            // `*out` gets the parser's structure of the root type (`lStack_90`,
            // in: the expected type), the object itself goes to `info[0]` (and
            // `info[4]`), `info+8` = success.
            let object = info[0] as usize;
            let ok = info[1] as u8 != 0;
            let type_hash = if structure != 0 { peek::<u32>(structure + 0x68) } else { None };
            if !ok || object == 0 {
                return Err(RowError::new(
                    1,
                    format!(
                        "the title's parser gave no object for {} (0x9df920, {} bytes; structure {structure:#x} type {:?}, info [{:#x} {:#x}])",
                        p.file,
                        bytes.len(),
                        type_hash.map(|h| format!("{h:#010x}")),
                        info[0],
                        info[1]
                    ),
                ));
            }
            // The post-load the store runs after placing a load (its slot 7):
            // the structure, and a block whose first word is the object.
            let struct_flags = peek::<u16>(structure + STRUCT_FLAGS).unwrap_or(0);
            if structure != 0 && readable(structure, 0x80) {
                // SAFETY: the title's post-load (bytes compared at install) with
                // the structure the parser just gave and our info block holding
                // the object, on the thread that loaded it.
                std::mem::transmute::<usize, PostLoadFn>(base + POST_LOAD)(structure, info.as_ptr());
            }
            tracing::info!(
                "keymap row: {}: loaded {object:#x}, structure {structure:#x} type {:?} flags {struct_flags:#06x} (post-load {}), then 0x3243e0",
                p.file,
                type_hash.map(|h| format!("{h:#010x}")),
                if struct_flags & 2 != 0 { "has work" } else { "nothing to do" }
            );
            let tree = peek::<usize>(object + PREFAB_TREE).unwrap_or(0);
            if tree == 0 {
                return Err(RowError::new(
                    1,
                    format!(
                        "{}: the prefab {object:#x} has no tree (+0x18 = 0; structure {structure:#x} type {:?}); object bytes [{}]",
                        p.file,
                        type_hash.map(|h| format!("{h:#010x}")),
                        hex_bytes(object, 0x60)
                    ),
                ));
            }
            let got = peek::<u32>(object + PREFAB_ID_HASH);
            if got != Some(id) {
                return Err(RowError::new(
                    1,
                    format!("{}: its Id hash +0x58 is {:?}, not joaat({}) = {id:#010x} (L5)", p.file, got.map(|h| format!("{h:#010x}")), p.id),
                ));
            }
            let mut handle = [0u32; 4];
            // SAFETY: the registry `[0x74fa580]` with a whole prefab of the
            // title's class, on the UI thread (the list's lookups run there).
            register(registry, object, handle.as_mut_ptr());
            // SAFETY: as above.
            let found = find(id);
            if found != object {
                return Err(RowError::new(1, format!("{}: the registry gives {found:#x} for {id:#010x}, not {object:#x}", p.file)));
            }
            objects[i] = object;
        }
        Ok(objects)
    }
}

/// Step 1 once (at the page's opening, or the first list build of the
/// separate tab); later calls say whether it is done.
pub(crate) fn prepare() -> bool {
    // SAFETY: every address here is the title's image or an object read out
    // of it (its globals, its live UI objects), read through
    // `crate::memcheck`'s checked copies; no Rust value owns that memory.
    unsafe {
        if stage() < 1 {
            return false;
        }
        match LOADED.load(Ordering::Acquire) {
            1 => return true,
            2 => return false,
            _ => {}
        }
        match step1_load_and_register() {
            Ok(objects) => {
                *OBJECTS.lock().unwrap_or_else(|e| e.into_inner()) = objects;
                LOADED.store(1, Ordering::Release);
                let list: Vec<String> =
                    PREFABS.iter().zip(objects).map(|(p, o)| format!("{} {:#010x} at {o:#x}", p.file, joaat(p.id))).collect();
                ok_once(1, || format!("{} prefabs loaded by the title's parser and registered: {}", PREFABS.len(), list.join(", ")));
                compare_with_original(objects[P_COPY]);
                true
            }
            Err(e) => {
                LOADED.store(2, Ordering::Release);
                fail(&e);
                false
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Step 2: the rows' type and the lookup.
// ---------------------------------------------------------------------------

/// The `Id` hash the lookup answers for `TYPE_ROW` (0 = none: the title's
/// own answer). Kept after a failure while rows of our type may be alive.
static ROW_PREFAB: AtomicU32 = AtomicU32::new(0);
static LOOKUPS_OURS: AtomicU64 = AtomicU64::new(0);
static ROWS_ADOPTED: AtomicU64 = AtomicU64::new(0);

type LookupFn = unsafe extern "C" fn(usize, u32, *mut u32, u32);

/// In place of `0x230eaa0`: our row type gets our prefab, any other key the
/// title's lookup.
unsafe extern "C" fn lookup_hook(map: usize, default: u32, out: *mut u32, key: u32) {
    let ours = if key == TYPE_ROW { ROW_PREFAB.load(Ordering::Acquire) } else { 0 };
    if ours != 0 && !out.is_null() {
        // SAFETY: the caller's out value (a local of `0x230e990`), which the
        // title's own first instruction writes.
        unsafe { out.write(ours) };
        LOOKUPS_OURS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the dictionary the title's caller is looking up in.
        #[cfg(feature = "diagnostics")]
        unsafe {
            crate::rowprobe::note_lookup(map, default, key, Some(ours))
        };
        return;
    }
    let original = ORIGINAL_LOOKUP.load(Ordering::Acquire);
    // SAFETY: the detour stored the copy before the hook could be reached;
    // the title's own arguments.
    unsafe { std::mem::transmute::<usize, LookupFn>(original)(map, default, out, key) };
    #[cfg(feature = "diagnostics")]
    if crate::rowprobe::probing() {
        // SAFETY: the out slot the title handed its own lookup and the
        // dictionary it looked up in (its stack or heap), just written by it.
        unsafe { crate::rowprobe::note_lookup(map, default, key, crate::memcheck::read::<u32>(out as usize)) };
    }
}

/// # Safety
/// `row`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn step2_adopt(row: usize, st: u8) -> Result<(), RowError> {
    // SAFETY: `row` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        let base = base();
        if peek::<usize>(row) != Some(base + GENERAL_INFO_VTABLE) || peek::<u32>(row + ROW_TYPE) != Some(TYPE_GENERAL_INFO) {
            return Err(RowError::new(2, format!("the row {row:#x} is not a GeneralInfo made by 0x239fb60")));
        }
        if !crate::memcheck::writable(row + ROW_TYPE, 4) {
            return Err(RowError::new(2, format!("the row {row:#x} cannot be written")));
        }
        let objects = *OBJECTS.lock().unwrap_or_else(|e| e.into_inner());
        let which = if *DESC_VALUE { P_ROW_DESC } else { P_COPY };
        if objects.get(which).copied().unwrap_or(0) == 0 {
            return Err(RowError::new(2, format!("the prefab {} is not registered", PREFABS[which].file)));
        }
        let answer = if st == 2 && *ORIGINAL { GENERAL_INFO_PREFAB } else { joaat(PREFABS[which].id) };
        ROW_PREFAB.store(answer, Ordering::Release);
        // SAFETY: a GeneralInfo row of the title's pool (class checked), on the
        // UI thread that is building it.
        ((row + ROW_TYPE) as *mut u32).write(TYPE_ROW);
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Step 3: the fields published by our copy of the vtable's slot 9.
// ---------------------------------------------------------------------------

/// What our slot 9 last published for a row (the setters compare and write
/// here: a sentinel at each build so the first publish always notifies).
#[repr(C)]
struct Stored {
    conflict: u8,
    key_conflict: [u8; 2],
    capturing: [u8; 2],
    token: [u64; 2],
    text: [u64; 2],
}

const UNSET_BOOL: u8 = 2;
const UNSET_PTR: u64 = 0;

impl Stored {
    const fn unset() -> Self {
        Self {
            conflict: UNSET_BOOL,
            key_conflict: [UNSET_BOOL; 2],
            capturing: [UNSET_BOOL; 2],
            token: [UNSET_PTR; 2],
            text: [UNSET_PTR; 2],
        }
    }
}

/// Per row object: its published values (boxes never freed: their address
/// is handed to the title's setters).
static STORED: LazyLock<Mutex<HashMap<usize, Box<Stored>>>> = LazyLock::new(Default::default);
static PUBLISHES: AtomicU64 = AtomicU64::new(0);
static PUBLISHED_FIELDS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static IN_PUBLISH: Cell<bool> = const { Cell::new(false) };
}

/// Our texts for the title: each distinct text once, kept for good (the
/// title may still read a pointer it was given).
fn interned(s: &str) -> u64 {
    static TEXTS: LazyLock<Mutex<HashMap<String, usize>>> = LazyLock::new(Default::default);
    let mut texts = TEXTS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&p) = texts.get(s) {
        return p as u64;
    }
    let mut bytes: Vec<u8> = s.bytes().filter(|&b| b != 0).collect();
    bytes.push(0);
    let p = Box::leak(bytes.into_boxed_slice()).as_ptr() as usize;
    texts.insert(s.to_owned(), p);
    p as u64
}

/// Our vtable copy (0 before step 3's install).
pub(crate) fn vtable_copy() -> usize {
    VTABLE_COPY.load(Ordering::Acquire)
}

/// A row's vtable is `GeneralInfo`'s or our copy of it.
pub(crate) fn is_row_vtable(vt: usize) -> bool {
    let base = base();
    (base != 0 && vt == base + GENERAL_INFO_VTABLE)
        || (vt != 0 && (vt == vtable_copy() || vt == VALUE_VTABLE.load(Ordering::Acquire)))
}

/// # Safety
/// `row`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn step3_adopt(row: usize) -> Result<(), RowError> {
    // SAFETY: `row` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        let base = base();
        let copy = vtable_copy();
        if copy == 0 {
            return Err(RowError::new(3, "no vtable copy (install)"));
        }
        if peek::<usize>(row) != Some(base + GENERAL_INFO_VTABLE) {
            return Err(RowError::new(3, format!("the row {row:#x} is not a GeneralInfo")));
        }
        if !crate::memcheck::writable(row, 8) {
            return Err(RowError::new(3, format!("the row {row:#x} cannot be written")));
        }
        {
            let mut stored = STORED.lock().unwrap_or_else(|e| e.into_inner());
            match stored.get_mut(&row) {
                Some(s) => **s = Stored::unset(),
                None => {
                    stored.insert(row, Box::new(Stored::unset()));
                }
            }
        }
        // SAFETY: a GeneralInfo row of the title's pool (class checked), on the
        // UI thread that is building it; the copy keeps slot 0 (the pool's free).
        (row as *mut usize).write(copy);
        Ok(())
    }
}

/// Steps 2 and 3 for a row `crate::keymapscreen` just made (`0x239fb60`, its
/// `+0x38`/`+0x40` called, our kind written), on the UI thread. A failure
/// drops the stage (the rows made from then on are the current ones, and
/// the page is built again).
///
/// # Safety
/// `row`: title memory (or 0) that no Rust value owns or borrows, of an
/// object alive for the call (on the UI thread), as `crate::memcheck::read`
/// requires.
pub(crate) unsafe fn adopt_row(row: usize) {
    // SAFETY: `row` as the caller promised (# Safety); every other address
    // is the title's image or an object read out of it, read through
    // `crate::memcheck`'s checked copies.
    unsafe {
        let st = stage();
        if st < 2 || !prepare() {
            return;
        }
        let result = step2_adopt(row, st).and_then(|()| if st >= 3 { step3_adopt(row) } else { Ok(()) });
        match result {
            Ok(()) => {
                ROWS_ADOPTED.fetch_add(1, Ordering::Relaxed);
            }
            Err(e) => fail(&e),
        }
    }
}

type PublishFn = unsafe extern "C" fn(usize, usize) -> u64;
type SetBoolFn = unsafe extern "C" fn(*mut u8, u8, usize, u32);
type SetU64Fn = unsafe extern "C" fn(*mut u64, u64, usize, u32);

/// A row's fields in the cells' terms (from `crate::keymapscreen`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RowFields {
    pub conflict: bool,
    pub token: [String; 2],
    pub text: [String; 2],
    pub key_conflict: [bool; 2],
    pub capturing: [bool; 2],
}

/// # Safety
/// `row`, `ctx`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn step3_publish(row: usize, ctx: usize) -> Result<u32, RowError> {
    // SAFETY: `row`, `ctx` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        let base = base();
        if peek::<usize>(row) != Some(vtable_copy()) {
            return Ok(0);
        }
        let Some(index) = crate::keymapscreen::row_of(row) else { return Ok(0) };
        if ctx == 0 || !crate::memcheck::writable(ctx, CTX_BYTES) {
            return Err(RowError::new(3, format!("slot 9's binding context {ctx:#x} is not writable memory")));
        }
        if peek::<usize>(base + BINDINGS).unwrap_or(0) == 0 {
            return Err(RowError::new(3, "the binding manager [0x9e24da8] is not made: the setters would do nothing"));
        }
        let fields = std::panic::catch_unwind(|| crate::keymapscreen::row_fields(index))
            .map_err(|_| RowError::new(3, format!("the row {index}'s fields could not be computed (panic caught)")))?;
        let Some(f) = fields else { return Ok(0) };
        let stored: *mut Stored = {
            let mut map = STORED.lock().unwrap_or_else(|e| e.into_inner());
            &mut **map.entry(row).or_insert_with(|| Box::new(Stored::unset())) as *mut Stored
        };
        let capturing = stage() >= 8;
        // SAFETY: the title's setters (bytes compared at install) with the
        // context its own slot 9 got, inside that call, on its thread; `stored`
        // is a box of ours that is never freed; the texts are kept for good.
        {
            let set_bool = std::mem::transmute::<usize, SetBoolFn>(base + SET_BOOL);
            let set_u64 = std::mem::transmute::<usize, SetU64Fn>(base + SET_U64);
            set_bool(&raw mut (*stored).conflict, u8::from(f.conflict), ctx, F_CONFLICT);
            for slot in 0..2 {
                set_u64(&raw mut (*stored).token[slot], interned(&f.token[slot]), ctx, F_TOKEN[slot]);
                set_u64(&raw mut (*stored).text[slot], interned(&f.text[slot]), ctx, F_TEXT[slot]);
                set_bool(&raw mut (*stored).key_conflict[slot], u8::from(f.key_conflict[slot]), ctx, F_KEY_CONFLICT[slot]);
                if capturing {
                    set_bool(&raw mut (*stored).capturing[slot], u8::from(f.capturing[slot]), ctx, F_CAPTURING[slot]);
                }
            }
        }
        if capturing && f.capturing.iter().any(|&c| c) {
            ok_once(8, || format!("row {index}: Key{}Capturing published true (the cell's input_mapping_flashing)", if f.capturing[0] { 1 } else { 2 }));
        }
        Ok(if capturing { 9 } else { 7 })
    }
}

/// Our slot 9: the title's (`Enabled`), then our fields.
unsafe extern "C" fn publish_hook(row: usize, ctx: usize) -> u64 {
    // SAFETY: the title's own arguments of this call (or the caller's promise)
    // and objects read out of them or of its image, read through
    // `crate::memcheck`'s checked copies, on the title's thread.
    unsafe {
        let base = base();
        // SAFETY: GeneralInfo's own slot 9 (bytes compared at install) with the
        // title's arguments.
        let r = std::mem::transmute::<usize, PublishFn>(base + PUBLISH_FN)(row, ctx);
        if stage() < 3 || IN_PUBLISH.with(Cell::get) {
            return r;
        }
        IN_PUBLISH.with(|c| c.set(true));
        dump_context(row, ctx);
        let result = step3_publish(row, ctx);
        IN_PUBLISH.with(|c| c.set(false));
        match result {
            Ok(0) => {}
            Ok(n) => {
                PUBLISHES.fetch_add(1, Ordering::Relaxed);
                PUBLISHED_FIELDS.fetch_add(u64::from(n), Ordering::Relaxed);
            }
            Err(e) => fail(&e),
        }
        r
    }
}

// ---------------------------------------------------------------------------
// Step 4: the cells' code events.
// ---------------------------------------------------------------------------

type EventsFn = unsafe extern "C" fn(usize, usize) -> u64;
type IsAFn = unsafe extern "C" fn(usize, *const u32) -> u8;
type ReadMemberFn = unsafe extern "C" fn(usize, *mut u32, u32, u32, *const MemberDesc) -> u64;

/// The member description the handler hands the data's reader.
#[repr(C)]
struct MemberDesc {
    kind: u32,
    flags: u16,
    pad: u16,
}

/// The screen whose update `crate::keymapscreen` follows (the handler's `rcx`).
static SCREEN: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn note_screen(screen: usize) {
    SCREEN.store(screen, Ordering::Release);
}

/// A vtable of the title's (in the image) and its slot `at`, also in it.
///
/// # Safety
/// `object`, `at`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn title_slot(object: usize, at: usize) -> Option<usize> {
    // SAFETY: `object`, `at` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        let vt = peek::<usize>(object)?;
        if !in_image(vt) {
            return None;
        }
        let f = peek::<usize>(vt + at)?;
        in_image(f).then_some(f)
    }
}

/// The event's hash, read the way `0x2350ba0` reads it (its own IsA tests
/// and the data's reader), or `None` for any other event.
///
/// # Safety
/// Inside the title's call of the handler, with its event.
unsafe fn event_hash(event: usize) -> Option<u32> {
    // SAFETY: the title's own arguments of this call (or the caller's promise)
    // and objects read out of them or of its image, read through
    // `crate::memcheck`'s checked copies, on the title's thread.
    unsafe {
        let base = base();
        let is_a = title_slot(event, 0)?;
        // SAFETY: the event's own IsA (its vtable's slot 0 in the image), as the
        // handler calls it.
        let is = |t: u32| { std::mem::transmute::<usize, IsAFn>(is_a)(event, &t) } != 0;
        if !is(EVENT_IS) || is(EVENT_IS_NOT) || !is(EVENT_IS_CODE) {
            return None;
        }
        let data = peek::<usize>(event + EVENT_DATA).filter(|&d| d != 0)?;
        let data_is_a = title_slot(data, 0)?;
        let reader = title_slot(data, DATA_READ_SLOT)?;
        let data_type = peek::<u32>(base + EVENT_DATA_TYPE)?;
        // SAFETY: as above, the data's own IsA and reader, the handler's arguments.
        {
            if std::mem::transmute::<usize, IsAFn>(data_is_a)(data, &data_type) == 0 {
                return None;
            }
            let mut hash = 0u32;
            let desc = MemberDesc { kind: 7, flags: 0xff01, pad: 0 };
            std::mem::transmute::<usize, ReadMemberFn>(reader)(data, &mut hash, 4, 0xb, &desc);
            Some(hash)
        }
    }
}

static EVENTS_SEEN: AtomicU64 = AtomicU64::new(0);

fn step4_event(screen: usize, hash: u32) -> Result<bool, RowError> {
    let (clear, slot) = match (EVENT_CELL.iter().position(|&h| h == hash), EVENT_CLEAR.iter().position(|&h| h == hash)) {
        (Some(s), _) => (false, s),
        (_, Some(s)) => (true, s),
        _ => return Ok(false),
    };
    let tracked = SCREEN.load(Ordering::Acquire);
    if tracked != 0 && screen != tracked {
        // Only our prefab sends these hashes; the handler's object and the
        // screen update's may simply differ (logged, not a failure).
        static LINES: AtomicU64 = AtomicU64::new(0);
        if LINES.fetch_add(1, Ordering::Relaxed) < 4 {
            tracing::info!(
                handler = format_args!("{screen:#x}"),
                screen_update = format_args!("{tracked:#x}"),
                "keymap row: a cell event's handler object is not the screen the page's update follows"
            );
        }
    }
    if !crate::keymapscreen::page_shown() {
        return Ok(false);
    }
    let Some(row) = crate::keymapscreen::focused_row() else {
        return Err(RowError::new(
            4,
            format!("cell event {hash:#010x} without a focused row of ours (provider +0x1b70 at stage 4, the focused widget from 5: L4)"),
        ));
    };
    EVENTS_SEEN.fetch_add(1, Ordering::Relaxed);
    let done = if clear {
        // The Delete key and the title's DeleteInputMapping may have cleared it already.
        crate::keymapscreen::slot_key(row, slot).is_some() && crate::keymapscreen::clear_click(row, slot)
    } else {
        crate::keymapscreen::click(row, slot)
    };
    ok_once(4, || {
        format!(
            "cell event {hash:#010x} ({} {}) on row {row} -> {}",
            if clear { "clear" } else { "click/Enter" },
            slot + 1,
            if done { "done" } else { "already busy (the key's own path took it)" }
        )
    });
    Ok(true)
}

/// In place of `0x2350ba0`: the title's handler (it ignores hashes it does
/// not know), then our cells' hashes.
unsafe extern "C" fn events_hook(screen: usize, event: usize) -> u64 {
    // SAFETY: the title's own arguments of this call (or the caller's promise)
    // and objects read out of them or of its image, read through
    // `crate::memcheck`'s checked copies, on the title's thread.
    unsafe {
        let ours = stage() >= 4 && event != 0 && readable(event, EVENT_DATA + 8);
        // SAFETY: inside the title's call, with its event.
        let hash = if ours { event_hash(event) } else { None };
        let original = ORIGINAL_EVENTS.load(Ordering::Acquire);
        // SAFETY: the detour stored the copy before the hook could be reached.
        let r = std::mem::transmute::<usize, EventsFn>(original)(screen, event);
        if let Some(hash) = hash
            && let Err(e) = step4_event(screen, hash)
        {
            fail(&e);
        }
        r
    }
}

// ---------------------------------------------------------------------------
// Steps 5 and 6: cells from widgets.
// ---------------------------------------------------------------------------

/// A pointer held in the first bytes of `w` that is one of our rows (or one
/// of its two interfaces): the row's index.
///
/// # Safety
/// `w`: title memory (or 0) that no Rust value owns or borrows, of an
/// object alive for the call (on the UI thread), as `crate::memcheck::read`
/// requires.
pub(crate) unsafe fn row_behind(w: usize) -> Option<u32> {
    // SAFETY: `w` as the caller promised (# Safety); every other address
    // is the title's image or an object read out of it, read through
    // `crate::memcheck`'s checked copies.
    unsafe {
        let base = base();
        (8..ITEM_SCAN).step_by(8).find_map(|off| {
            let p = peek::<usize>(w + off)?;
            if p < 0x1_0000 || p >> 47 != 0 || p % 8 != 0 {
                return None;
            }
            if let Some(r) = crate::keymapscreen::row_of(p) {
                return Some(r);
            }
            let vt = peek::<usize>(p)?;
            ROW_INTERFACES
                .iter()
                .find(|&&(iv, _)| vt == base + iv)
                .and_then(|&(_, back)| crate::keymapscreen::row_of(p - back))
        })
    }
}

fn slot_by_name(name: u32) -> Option<usize> {
    CELL_NAMES.iter().position(|names| names.contains(&name))
}

/// The row and cell of one of our cell widgets (or of a widget inside one,
/// at most 4 levels down). `Ok(None)`: not a cell of ours.
///
/// # Safety
/// `widget`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn cell_of(widget: usize, step: u8) -> Result<Option<(u32, usize)>, RowError> {
    // SAFETY: `widget` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        let mut cell = widget;
        let mut slot = None;
        for _ in 0..5 {
            if cell == 0 {
                return Ok(None);
            }
            let Some(name) = peek::<u32>(cell + WIDGET_NAME) else { return Ok(None) };
            if let Some(s) = slot_by_name(name) {
                slot = Some(s);
                break;
            }
            cell = peek::<usize>(cell + WIDGET_PARENT).unwrap_or(0);
        }
        let Some(slot) = slot else { return Ok(None) };
        let stack = peek::<usize>(cell + WIDGET_PARENT).unwrap_or(0);
        let stack_name = if stack != 0 { peek::<u32>(stack + WIDGET_NAME) } else { None };
        if !stack_name.is_some_and(|n| STACK_NAMES.contains(&n)) {
            return Err(RowError::new(
                step,
                format!("the cell {cell:#x}'s parent {stack:#x} is not STACK_Cells (name {:?})", stack_name.map(|n| format!("{n:#010x}"))),
            ));
        }
        // The cell's place in the pile must agree with its name.
        let count = peek::<u32>(stack + WIDGET_CHILD_COUNT).unwrap_or(0).min(8) as usize;
        let children = peek::<usize>(stack + WIDGET_CHILDREN).unwrap_or(0);
        let place = (0..count).find(|&i| children != 0 && peek::<usize>(children + i * 8) == Some(cell));
        if place.is_some_and(|p| p != slot) {
            return Err(RowError::new(step, format!("CELL_{} is child {} of STACK_Cells", slot + 1, place.unwrap_or(0))));
        }
        let root = peek::<usize>(stack + WIDGET_PARENT).unwrap_or(0);
        let row = [root, stack, cell].into_iter().filter(|&w| w != 0).find_map(|w| row_behind(w));
        match row {
            Some(r) => Ok(Some((r, slot))),
            None => Err(RowError::new(step, format!("no row of ours behind CELL_{} {cell:#x} (item {root:#x})", slot + 1))),
        }
    }
}

#[derive(Clone, Copy)]
struct FocusNote {
    /// The focused screen's leaf as a cell of ours (`None`: the focus is
    /// elsewhere), from the last look that could read it.
    cell: Option<(u32, usize)>,
    /// When a look last read the focus (`None`: none since the page opened).
    at: Option<Instant>,
    leaf: usize,
    leaf_name: u32,
    looks: u64,
    resolved: u64,
}

static FOCUS: Mutex<FocusNote> =
    Mutex::new(FocusNote { cell: None, at: None, leaf: 0, leaf_name: 0, looks: 0, resolved: 0 });

/// The last widget that looked like a cell of ours but could not be read
/// as one (said by step 5's check if no cell is ever found).
static FOCUS_ERROR: Mutex<Option<String>> = Mutex::new(None);

/// The menu pointer's look on the focused screen: its focused leaf widget
/// (the title's `0x232f110` on the root nav). Reads only. A widget that
/// cannot be read as a cell is noted, not a failure (the list may be in
/// the middle of a rebuild): step 5's check decides.
///
/// # Safety
/// `leaf`: title memory (or 0) that no Rust value owns or borrows, of an
/// object alive for the call (on the UI thread), as `crate::memcheck::read`
/// requires.
pub(crate) unsafe fn note_focus(leaf: usize) {
    // SAFETY: `leaf` as the caller promised (# Safety); every other address
    // is the title's image or an object read out of it, read through
    // `crate::memcheck`'s checked copies.
    unsafe {
        if stage() < 4 || !crate::keymapscreen::page_shown() {
            return;
        }
        let read = cell_of(leaf, 5);
        let mut f = FOCUS.lock().unwrap_or_else(|e| e.into_inner());
        f.looks += 1;
        f.leaf = leaf;
        f.leaf_name = peek::<u32>(leaf + WIDGET_NAME).unwrap_or(0);
        match read {
            Ok(Some(c)) => {
                f.cell = Some(c);
                f.at = Some(Instant::now());
                f.resolved += 1;
            }
            // Read, and not a cell of ours: the focus is elsewhere (the tabs).
            Ok(None) => {
                f.cell = None;
                f.at = Some(Instant::now());
            }
            // Cell-like but not readable as one: the last answer stays.
            Err(e) => {
                drop(f);
                *FOCUS_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = Some(e.reason);
            }
        }
    }
}

/// The focused item's width as a share of the screen's top widget, from the
/// menu pointer's look on the focused screen, and when (the wide page
/// compares the Controls tab's row with its own).
static FOCUS_WIDTH: Mutex<Option<(f32, Instant)>> = Mutex::new(None);

/// The menu pointer's look: the focused item's rect and the top widget's
/// (any stage; reads nothing).
pub(crate) fn note_focus_rect(item: [f32; 4], canvas: [f32; 4]) {
    if !(item[2].is_finite() && canvas[2].is_finite() && item[2] > 0.0 && canvas[2] > 0.0) {
        return;
    }
    *FOCUS_WIDTH.lock().unwrap_or_else(|e| e.into_inner()) = Some((item[2] / canvas[2], Instant::now()));
}

/// The last focused item's width share.
pub(crate) fn focus_width() -> Option<f32> {
    FOCUS_WIDTH.lock().unwrap_or_else(|e| e.into_inner()).map(|(w, _)| w)
}

/// The focused item's width share noted after `since` (a little after, so
/// the rebuilt list is the one measured).
pub(crate) fn focus_width_since(since: Instant) -> Option<f32> {
    FOCUS_WIDTH
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .filter(|&(_, at)| at > since + Duration::from_millis(300))
        .map(|(w, _)| w)
}

/// The focused cell read from the focused widget by the last look (the
/// focus only moves with the nav, whose calls make the looks).
fn widget_focus() -> Option<(u32, usize)> {
    let f = *FOCUS.lock().unwrap_or_else(|e| e.into_inner());
    f.at.and(f.cell)
}

/// Step 6: the cell under the mouse (the menu pointer's item), for its
/// clicks. `None`: not a cell of ours, or the stage is below 6.
///
/// # Safety
/// `widget`: title memory (or 0) that no Rust value owns or borrows, of an
/// object alive for the call (on the UI thread), as `crate::memcheck::read`
/// requires.
pub(crate) unsafe fn cell_hit(widget: usize) -> Option<(u32, usize)> {
    // SAFETY: `widget` as the caller promised (# Safety); every other address
    // is the title's image or an object read out of it, read through
    // `crate::memcheck`'s checked copies.
    unsafe {
        if stage() < 6 {
            return None;
        }
        match cell_of(widget, 6) {
            Ok(Some(hit)) => {
                ok_once(6, || format!("the mouse is on CELL_{} of row {} (its own widget, not the half of the row)", hit.1 + 1, hit.0));
                Some(hit)
            }
            Ok(None) => None,
            Err(e) => {
                fail(&e);
                None
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Log-only dump of how the parser and the binding manager see a row (stage
// 1 on, once per session; reads through `crate::memcheck` only, nothing is
// written or called).
// ---------------------------------------------------------------------------

/// Parser descriptors (`.data`): `GeneralInfo` (`0x6a3c2b6a`), its base
/// (`0x5863010` -> `0x687df30`) and the two after it.
const DUMP_DESCRIPTORS: [(&str, usize); 4] = [
    ("GeneralInfo", 0x0687_dcc8),
    ("base of GeneralInfo", 0x0687_df30),
    ("next 1", 0x0687_df50),
    ("next 2", 0x0687_df70),
];
/// A descriptor: `+0` the structure made at run time (`0xc884b0`), `+8` the
/// member table `{u8 flags, u16 count, u16 offsets[count]}` (`0xc88700`),
/// `+0x10` name hash, `+0x14` size, `+0x18` flags, `+0x1a + 4i` member i's
/// data offset.
const DESC_MEMBER_OFFSETS: usize = 0x1a;
/// The run-time structure (0x80 bytes): `+8` base, `+0x20` members,
/// `+0x28` u16 count, `+0x68` hash, `+0x70` size. A member: `+8` its record
/// (`+0x10` data offset, `+0x18` name hash?, `+0x1c` type: `0xdeee40`).
const STRUCT_MEMBERS: usize = 0x20;
const STRUCT_MEMBER_COUNT: usize = 0x28;
const MOST_DUMPED: usize = 64;

/// # Safety
/// `at`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn hex_bytes(at: usize, len: usize) -> String {
    // SAFETY: `at` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        let mut buf = vec![0u8; len];
        if at == 0 || !crate::memcheck::read_bytes(at, &mut buf) {
            return "unreadable".to_owned();
        }
        buf.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
    }
}

fn rva_of(p: usize) -> String {
    if in_image(p) { format!("image+{:#x}", p - base()) } else { format!("{p:#x}") }
}

/// One descriptor and the structure the title made from it.
fn dump_descriptor(name: &str, rva: usize) {
    // SAFETY: every address here is the title's image or an object read out
    // of it (its globals, its live UI objects), read through
    // `crate::memcheck`'s checked copies; no Rust value owns that memory.
    unsafe {
        let base = base();
        let desc = base + rva;
        let made = peek::<usize>(desc).unwrap_or(0);
        let table = peek::<usize>(desc + 8).unwrap_or(0);
        let hash = peek::<u32>(desc + 0x10).unwrap_or(0);
        let size = peek::<u32>(desc + 0x14).unwrap_or(0);
        let flags = peek::<u16>(desc + 0x18).unwrap_or(0);
        let count = if table != 0 { peek::<u16>(table + 1).unwrap_or(0) } else { 0 };
        tracing::info!(
            "keymap row: parser dump {name} desc {}: made {} table {} hash {hash:#010x} size {size:#x} flags {flags:#06x} members in table {count}; desc bytes [{}]; table bytes [{}]",
            rva_of(desc),
            rva_of(made),
            rva_of(table),
            hex_bytes(desc, 0x60),
            hex_bytes(table, 0x40)
        );
        for i in 0..usize::from(count).min(MOST_DUMPED) {
            let rel = peek::<u16>(table + 3 + i * 2).unwrap_or(0);
            let record = table + usize::from(rel);
            let offset = peek::<u32>(desc + DESC_MEMBER_OFFSETS + i * 4).unwrap_or(u32::MAX);
            tracing::info!(
                "keymap row: parser dump {name} table member {i}: record {} (+{rel:#x}) desc offset {offset:#x}; record bytes [{}]",
                rva_of(record),
                hex_bytes(record, 0x30)
            );
        }
        if made == 0 {
            return;
        }
        let members = peek::<usize>(made + STRUCT_MEMBERS).unwrap_or(0);
        let n = peek::<u16>(made + STRUCT_MEMBER_COUNT).unwrap_or(0);
        tracing::info!(
            "keymap row: parser dump {name} structure {}: base {} members {} count {n}; bytes [{}]",
            rva_of(made),
            rva_of(peek::<usize>(made + 8).unwrap_or(0)),
            rva_of(members),
            hex_bytes(made, 0x80)
        );
        for i in 0..usize::from(n).min(MOST_DUMPED) {
            let member = if members != 0 { peek::<usize>(members + i * 8).unwrap_or(0) } else { 0 };
            let record = if member != 0 { peek::<usize>(member + 8).unwrap_or(0) } else { 0 };
            tracing::info!(
                "keymap row: parser dump {name} structure member {i}: object {} vtable {} record {}: data offset {:?} hash@+0x18 {:?} type@+0x1c {:?}; member bytes [{}]; record bytes [{}]",
                rva_of(member),
                rva_of(peek::<usize>(member).unwrap_or(0)),
                rva_of(record),
                peek::<u64>(record + 0x10).map(|o| format!("{o:#x}")),
                peek::<u32>(record + 0x18).map(|h| format!("{h:#010x}")),
                peek::<u8>(record + 0x1c),
                hex_bytes(member, 0x20),
                hex_bytes(record, 0x30)
            );
        }
    }
}

/// The binding manager `[0x9e24da8]`: its map at `+0x18` (groups) / `+0x20`
/// (groups of 400 bytes: 16 control bytes, 16 entries of 0x18 `{u32 key,
/// +8 holder, +0x10 counted}`), keyed by a path's first hash (`0x3877d0`).
fn dump_bindings() {
    // SAFETY: every address here is the title's image or an object read out
    // of it (its globals, its live UI objects), read through
    // `crate::memcheck`'s checked copies; no Rust value owns that memory.
    unsafe {
        let base = base();
        let mgr = peek::<usize>(base + BINDINGS).unwrap_or(0);
        if mgr == 0 {
            tracing::info!("keymap row: parser dump binding manager [0x9e24da8] not made");
            return;
        }
        let groups = peek::<u32>(mgr + 0x18).unwrap_or(0);
        let data = peek::<usize>(mgr + 0x20).unwrap_or(0);
        tracing::info!(
            "keymap row: parser dump binding manager {mgr:#x}: groups {groups} at {data:#x}; owner thread field {:?}; bytes [{}]",
            peek::<u64>(mgr + 8),
            hex_bytes(mgr, 0x30)
        );
        if data == 0 || groups == 0 || groups > 4096 {
            return;
        }
        let mut shown = 0usize;
        for g in 0..groups as usize {
            let group = data + g * 400;
            let mut control = [0u8; 16];
            if !crate::memcheck::read_bytes(group, &mut control) {
                break;
            }
            for (slot, &c) in control.iter().enumerate() {
                if c & 0x80 != 0 || shown >= MOST_DUMPED {
                    continue;
                }
                let entry = group + 0x10 + slot * 0x18;
                let key = peek::<u32>(entry).unwrap_or(0);
                let holder = peek::<usize>(entry + 8).unwrap_or(0);
                let counted = peek::<usize>(entry + 0x10).unwrap_or(0);
                // Two lists in the holder: `+0x20` element size, `+0x24` count,
                // `+0x28` data; the same at `+0x30` (06/12 dump: size 0x10).
                let list = |at: usize| -> String {
                    let size = peek::<u32>(holder + at).unwrap_or(0) as usize;
                    let n = peek::<u32>(holder + at + 4).unwrap_or(0) as usize;
                    let data = peek::<usize>(holder + at + 8).unwrap_or(0);
                    if size == 0 || size > 0x40 || data == 0 {
                        return format!("size {size:#x} n {n}");
                    }
                    let shown: Vec<String> = (0..n.min(6)).map(|i| hex_bytes(data + i * size, size)).collect();
                    format!("size {size:#x} n {n}: {}", shown.join(" | "))
                };
                tracing::info!(
                    "keymap row: parser dump binding root key {key:#010x}: holder {} (vtable {}) counted {}; holder bytes [{}]; list +0x20 [{}]; list +0x30 [{}]; counted bytes [{}]",
                    rva_of(holder),
                    rva_of(peek::<usize>(holder).unwrap_or(0)),
                    rva_of(counted),
                    hex_bytes(holder, 0x40),
                    list(0x20),
                    list(0x30),
                    hex_bytes(counted, 0x20)
                );
                shown += 1;
            }
        }
    }
}

static DUMPED: AtomicBool = AtomicBool::new(false);

/// # Safety
/// `v`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn heap_ptr(v: usize) -> bool {
    // SAFETY: `v` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        v >= 0x1_0000 && v >> 47 == 0 && v % 8 == 0 && !in_image(v) && readable(v, 8)
    }
}

/// Our copy of `GeneralInfo` against the title's own prefab, side by side
/// (log only, once): the prefab objects, their trees, and for each pointer
/// of the tree's first 0x200 bytes the pointed object's first qword
/// (vtable) and 0x40 bytes. Lines where one is zero and the other is not,
/// or the classes differ, are what our load lacks.
///
/// # Safety
/// `copy`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn compare_with_original(copy: usize) {
    // SAFETY: `copy` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        static DONE: AtomicBool = AtomicBool::new(false);
        if DONE.swap(true, Ordering::AcqRel) || copy == 0 {
            return;
        }
        let base = base();
        // SAFETY: the registry's lookup (bytes compared at install), on the UI thread.
        let original = std::mem::transmute::<usize, FindFn>(base + FIND)(GENERAL_INFO_PREFAB);
        tracing::info!(
            "keymap row: copy vs original: prefab original {original:#x} [{}] copy {copy:#x} [{}]",
            hex_bytes(original, 0x60),
            hex_bytes(copy, 0x60)
        );
        if original == 0 {
            return;
        }
        let (to, tc) = (peek::<usize>(original + PREFAB_TREE).unwrap_or(0), peek::<usize>(copy + PREFAB_TREE).unwrap_or(0));
        tracing::info!(
            "keymap row: copy vs original: tree original {} (vtable {}) copy {} (vtable {}); original tree [{}]; copy tree [{}]",
            rva_of(to),
            rva_of(peek::<usize>(to).unwrap_or(0)),
            rva_of(tc),
            rva_of(peek::<usize>(tc).unwrap_or(0)),
            hex_bytes(to, 0x200),
            hex_bytes(tc, 0x200)
        );
        if to == 0 || tc == 0 {
            return;
        }
        let mut lines = 0;
        for off in (0..0x200).step_by(8) {
            let (a, b) = (peek::<usize>(to + off).unwrap_or(0), peek::<usize>(tc + off).unwrap_or(0));
            let (pa, pb) = (heap_ptr(a), heap_ptr(b));
            let zero_diff = (a == 0) != (b == 0);
            let (va, vb) = (if pa { peek::<usize>(a).unwrap_or(0) } else { 0 }, if pb { peek::<usize>(b).unwrap_or(0) } else { 0 });
            let class_diff = pa && pb && va != vb;
            let value_diff = !pa && !pb && a != b;
            if (zero_diff || class_diff || value_diff || (pa && pb)) && lines < 64 {
                lines += 1;
                tracing::info!(
                    "keymap row: copy vs original: tree +{off:#05x}: original {a:#x} ({}) copy {b:#x} ({}){}{}{}; original [{}] copy [{}]",
                    if pa { rva_of(va) } else { "-".to_owned() },
                    if pb { rva_of(vb) } else { "-".to_owned() },
                    if zero_diff { " ZERO-DIFF" } else { "" },
                    if class_diff { " CLASS-DIFF" } else { "" },
                    if value_diff { " VALUE-DIFF" } else { "" },
                    if pa { hex_bytes(a, 0x40) } else { String::new() },
                    if pb { hex_bytes(b, 0x40) } else { String::new() }
                );
            }
        }
    }
}

/// Once per session, at the page's opening (stage 1 on): what the parser
/// and the binding manager hold, to decide where our fields can live.
fn parser_dump() {
    if DUMPED.swap(true, Ordering::AcqRel) || base() == 0 {
        return;
    }
    for (name, rva) in DUMP_DESCRIPTORS {
        dump_descriptor(name, rva);
    }
    dump_bindings();
}

/// The binding context slot 9 gets (stage 3 on, first rows only): its path.
///
/// # Safety
/// `row`, `ctx`: title memory (or 0) that no Rust value owns
/// or borrows, of objects alive for the call (on the UI thread), as
/// `crate::memcheck::read` requires.
unsafe fn dump_context(row: usize, ctx: usize) {
    // SAFETY: `row`, `ctx` as the caller promised (# Safety);
    // every other address is the title's image or an object read out of it,
    // read through `crate::memcheck`'s checked copies.
    unsafe {
        static LINES: AtomicU64 = AtomicU64::new(0);
        if LINES.fetch_add(1, Ordering::Relaxed) >= 4 {
            return;
        }
        let count = peek::<u32>(ctx + 0xd0).unwrap_or(0).min(40) as usize;
        let path: Vec<String> =
            (0..count).map(|i| peek::<u32>(ctx + 0x10 + i * 4).map_or_else(|| "?".to_owned(), |h| format!("{h:08x}"))).collect();
        tracing::info!(
            "keymap row: parser dump slot 9 context of row {row:#x}: ctx {ctx:#x} [+0 {:?}, +8 {:?}] path ({count}) [{}]; ctx bytes [{}]",
            peek::<u64>(ctx).map(|v| format!("{v:#x}")),
            peek::<u64>(ctx + 8),
            path.join(" "),
            hex_bytes(ctx, 0x20)
        );
    }
}

// ---------------------------------------------------------------------------
// The page's life (from `crate::keymapscreen`'s screen update, UI thread).
// ---------------------------------------------------------------------------

static PAGE_SINCE: Mutex<Option<Instant>> = Mutex::new(None);
static CHECKED: AtomicU8 = AtomicU8::new(0);

/// The page was opened: the checks start again, one ok line per step.
pub(crate) fn on_page_open() {
    SAID_OK.lock().unwrap_or_else(|e| e.into_inner()).clear();
    *PAGE_SINCE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    CHECKED.store(0, Ordering::Release);
    LOOKUPS_OURS.store(0, Ordering::Relaxed);
    PUBLISHES.store(0, Ordering::Relaxed);
    PUBLISHED_FIELDS.store(0, Ordering::Relaxed);
    ROWS_ADOPTED.store(0, Ordering::Relaxed);
    *FOCUS.lock().unwrap_or_else(|e| e.into_inner()) = FocusNote { cell: None, at: None, leaf: 0, leaf_name: 0, looks: 0, resolved: 0 };
    *FOCUS_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = None;
    if stage() >= 1 {
        parser_dump();
        prepare();
    }
    if stage() >= 7 {
        ok_once(7, || format!("\"press a key\" gives up after {} s", CAPTURE_TIMEOUT.as_secs()));
    }
}

fn step2_check(elapsed: Duration) -> Result<bool, RowError> {
    let lookups = LOOKUPS_OURS.load(Ordering::Relaxed);
    if lookups > 0 {
        ok_once(2, || {
            format!(
                "{} rows typed LarpKeymapRow {TYPE_ROW:#010x}; the list asked for it {lookups} times -> prefab {:#010x}",
                ROWS_ADOPTED.load(Ordering::Relaxed),
                ROW_PREFAB.load(Ordering::Acquire)
            )
        });
        return Ok(true);
    }
    if elapsed >= CHECK_AFTER {
        return Err(RowError::new(
            2,
            format!(
                "the list never asked 0x230eaa0 for LarpKeymapRow in {} ms ({} rows typed; L2: the item's key is not the row's +0x34?)",
                elapsed.as_millis(),
                ROWS_ADOPTED.load(Ordering::Relaxed)
            ),
        ));
    }
    Ok(false)
}

fn step3_check(elapsed: Duration) -> Result<bool, RowError> {
    let n = PUBLISHES.load(Ordering::Relaxed);
    if n > 0 {
        ok_once(3, || {
            format!(
                "slot 9 of our rows published {} fields in {n} calls (Key1/Key2Token, Key1/Key2Text, Conflict, Key1/Key2Conflict; label = name only)",
                PUBLISHED_FIELDS.load(Ordering::Relaxed)
            )
        });
        return Ok(true);
    }
    if elapsed >= CHECK_AFTER {
        return Err(RowError::new(3, format!("slot 9 of our rows was never called in {} ms", elapsed.as_millis())));
    }
    Ok(false)
}

fn step5_check(elapsed: Duration, index_row: Option<u32>) -> Result<bool, RowError> {
    let f = *FOCUS.lock().unwrap_or_else(|e| e.into_inner());
    if f.resolved > 0
        && let Some((row, slot)) = f.cell
    {
        ok_once(5, || {
            format!(
                "focused cell read from the focused widget: row {row} CELL_{} (the list's index +0x1b70 says row {:?}; {} looks)",
                slot + 1,
                index_row,
                f.looks
            )
        });
        return Ok(true);
    }
    if elapsed >= CHECK_AFTER {
        return Err(RowError::new(
            5,
            format!(
                "no cell of ours was the focused widget in {} ms ({} looks of the menu pointer; last leaf {:#x}, name {:#010x}; {})",
                elapsed.as_millis(),
                f.looks,
                f.leaf,
                f.leaf_name,
                FOCUS_ERROR.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| "no cell-like widget seen".to_owned())
            ),
        ));
    }
    Ok(false)
}

/// Each screen update while the page shows its rows: the checks of steps
/// 2, 3 and 5 (each waits [`CHECK_AFTER`] for the title), and at stage 5 on
/// the focused (row, cell) read from the focused widget. `index_row` is the
/// row the list's index `+0x1b70` gives (logged against the widget's, L4).
pub(crate) fn frame(index_row: Option<u32>) -> Option<Option<(u32, usize)>> {
    let st = stage();
    if st < 2 {
        return None;
    }
    let elapsed = {
        let mut since = PAGE_SINCE.lock().unwrap_or_else(|e| e.into_inner());
        since.get_or_insert_with(Instant::now).elapsed()
    };
    let checked = CHECKED.load(Ordering::Acquire);
    let mut now_checked = checked;
    let checks: [(u8, u8, fn(Duration) -> Result<bool, RowError>); 2] = [(2, 1, step2_check), (3, 2, step3_check)];
    for (step, bit, check) in checks {
        if st >= step && checked & bit == 0 {
            match check(elapsed) {
                Ok(true) => now_checked |= bit,
                Ok(false) => {}
                Err(e) => {
                    fail(&e);
                    return None;
                }
            }
        }
    }
    if st >= 5 && checked & 4 == 0 {
        match step5_check(elapsed, index_row) {
            Ok(true) => now_checked |= 4,
            Ok(false) => {}
            Err(e) => {
                fail(&e);
                return None;
            }
        }
    }
    if now_checked != checked {
        CHECKED.store(now_checked, Ordering::Release);
    }
    let widget = widget_focus();
    if st >= 4 && widget.is_some() && index_row.is_some() && widget.map(|w| w.0) != index_row {
        static LINES: AtomicU64 = AtomicU64::new(0);
        if LINES.fetch_add(1, Ordering::Relaxed) < 40 {
            tracing::info!(
                widget_row = ?widget.map(|w| w.0),
                widget_cell = ?widget.map(|w| w.1 + 1),
                index_row = ?index_row,
                "keymap row: L4 the list's index +0x1b70 and the focused widget name different rows"
            );
        }
    }
    (st >= 5).then_some(widget)
}

/// Step 7: "press a key" started at `since` gives up now.
pub(crate) fn capture_timed_out(since: Instant) -> bool {
    stage() >= 7 && since.elapsed() >= CAPTURE_TIMEOUT
}

/// The rows of the page have cells that focus (stage 4 on): a row without
/// a nav (the "restore all" row) could not be reached in that list.
pub(crate) fn cells_focus() -> bool {
    stage() >= 4
}

/// Advisory, as `crate::memcheck::readable`, but answered by two one-byte
/// guarded copies (its first and last byte): `crate::memcheck` keeps the
/// guarded reads' answers for the heap too (200 ms), while a raw
/// `crate::memcheck::readable` asks the kernel again for every heap object.
/// A walk of the UI tree makes thousands of these checks: raw, they cost
/// ~0.5 ms each in the title's big pools (a 13 s frame on the Terms screen).
///
/// # Safety
/// `at` is title memory no Rust value owns or borrows (as `crate::memcheck::read`).
unsafe fn readable(at: usize, len: usize) -> bool {
    let Some(last) = at.checked_add(len.max(1) - 1) else {
        return false;
    };
    // SAFETY: one-byte guarded copies of the title's memory (the caller's
    // promise) into locals; a page gone fails the copy instead of faulting.
    unsafe { crate::memcheck::read::<u8>(at).is_some() && crate::memcheck::read::<u8>(last).is_some() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_are_the_studys() {
        assert_eq!(TYPE_ROW, 0x8dbf_09c0);
        assert_eq!(F_CONFLICT, 0x998e_2e62);
        assert_eq!(F_TOKEN, [0xf1aa_1176, 0x477c_dfb6]);
        assert_eq!(F_TEXT, [0xff16_6a89, 0x56f2_269e]);
        assert_eq!(F_KEY_CONFLICT, [0xe4a3_fd3d, 0xf8d7_5e0c]);
        assert_eq!(F_CAPTURING, [0xeca0_becf, 0x1f90_51b9]);
        assert_eq!(EVENT_CELL, [0x1ced_6473, 0x171b_58cf]);
        assert_eq!(EVENT_CLEAR, [0xc219_2de0, 0x41aa_acf9]);
        assert_eq!(hash_exact("Value"), 0xf4e5_3011);
        assert_eq!(hash_exact("Enabled"), 0x769b_5cd3);
        assert_eq!(hash_exact("GeneralInfo"), TYPE_GENERAL_INFO);
        assert_eq!(joaat(PREFABS[P_COPY].id), 0xe6d0_89e5);
        assert_eq!(joaat(PREFABS[P_ROW_DESC].id), 0x042d_8503);
        assert_eq!(GENERAL_INFO_PREFAB, 0xc454_e1e9);
    }

    #[test]
    fn stages_parse() {
        assert_eq!(parse_stage(None), Ok(0));
        assert_eq!(parse_stage(Some("")), Ok(0));
        assert_eq!(parse_stage(Some(" 2 ")), Ok(2));
        assert!(parse_stage(Some("3")).is_err());
        assert!(parse_stage(Some("8")).is_err());
        assert!(parse_stage(Some("x")).is_err());
        assert!(!sources_test());
    }

    /// A document laid out as the title's `GeneralInfo` (the nodes the
    /// patch reads, with the value column's two links).
    fn general_info() -> Element {
        let path = |p: &str| {
            Element::with_children(
                "MemberPath",
                vec![Node::Element(Element::with_text("PathType", "PATH_LOCAL")), Node::Element(Element::with_text("Path", p))],
            )
        };
        let link = |member: &str, source: &str| {
            Element::with_children(
                "Item",
                vec![
                    Node::Element(path(member)),
                    Node::Element(Element::with_children("BindingSetup", vec![Node::Element(Element::with_text("Path", source))])),
                    Node::Element(Element::with_text("LinkAttributes", "OPTIONAL_LINK")),
                ],
            )
        };
        let value = Element::with_children(
            "Item",
            vec![
                Node::Element(Element::with_children(
                    "BindingSet",
                    vec![Node::Element(Element::with_children(
                        "LinkRequests",
                        vec![Node::Element(link("BindingSet.LinkRequests.1.ConversionID", "Converter")), Node::Element(link("RawText", "Value"))],
                    ))],
                )),
                Node::Int("column".into(), 3),
                Node::Element(Element::with_text("Name", "TXT_Value")),
                Node::Element(Element::with_text("HAlign", "RIGHT")),
            ],
        );
        Element::with_children(
            "rage__fwuiPrefab",
            vec![
                Node::Element(Element::with_text("Id", GENERAL_INFO_ID)),
                Node::Element(Element::with_children("PrefabObject", vec![Node::Element(value)])),
            ],
        )
    }

    #[test]
    fn the_copy_changes_the_id_only() {
        let title = general_info();
        let copy = patch_copy(&title).unwrap();
        assert_eq!(copy.child("Id").and_then(Element::text_str), Some(PREFABS[P_COPY].id));
        assert_eq!(copy.child("PrefabObject"), title.child("PrefabObject"));
    }

    #[test]
    fn the_desc_prefab_binds_the_value_column_to_the_description() {
        let ours = patch_desc(&general_info()).unwrap();
        assert_eq!(ours.child("Id").and_then(Element::text_str), Some(PREFABS[P_ROW_DESC].id));
        let value = ours.child("PrefabObject").and_then(|o| o.child("Item")).unwrap();
        let links = value.child("BindingSet").and_then(|b| b.child("LinkRequests")).unwrap();
        assert_eq!(links.children.len(), 1);
        let Node::Element(link) = &links.children[0] else { panic!("an element") };
        assert_eq!(link.child("MemberPath").and_then(|m| m.child("Path")).and_then(Element::text_str), Some("Text"));
        assert_eq!(link.child("BindingSetup").and_then(|m| m.child("Path")).and_then(Element::text_str), Some("Description"));
        assert_eq!(link.child("LinkAttributes").and_then(Element::text_str), Some("OPTIONAL_LINK"));
        assert_eq!(value.children.last(), Some(&Node::Bool("IsRichText".into(), true)));
        // Encoded, decoded: the same document.
        let bytes = rbf0::encode(&ours).unwrap();
        assert_eq!(rbf0::decode(&bytes).unwrap(), ours);
    }

    #[test]
    fn another_document_is_not_patched() {
        let mut other = general_info();
        *other.child_mut("Id").unwrap() = Element::with_text("Id", "settings_menu/other");
        assert!(patch_copy(&other).unwrap_err().contains("settings_menu/other"));
        assert!(patch_desc(&other).is_err());
        let mut one_link = general_info();
        let value = named_mut(&mut one_link, "TXT_Value").unwrap();
        value.child_mut("BindingSet").unwrap().child_mut("LinkRequests").unwrap().children.pop();
        assert_eq!(patch_desc(&one_link).unwrap_err(), "TXT_Value has 1 LinkRequests nodes, not 2");
        assert!(!is_general_info(b"RBF0 settings_menu/other"));
        assert!(is_general_info(&rbf0::encode(&general_info()).unwrap()));
        assert!(built(P_COPY).is_err(), "nothing kept without the title");
    }

    /// The document the public build kept by mistake (09/12 run, 22,424
    /// bytes): the `settings_flow` flow block (entry `001106`), which names
    /// the prefab among its streaming dependencies, loaded before it. Laid
    /// out as it (root, `ID`, the dependency named), it is not taken; nor is
    /// the `..._value_link` prefab (`000752`), whose `Id` begins with ours.
    #[test]
    fn a_document_that_names_the_prefab_is_not_kept() {
        let dependency = |name: &str| {
            let mut item = Element::with_children("Item", vec![Node::Element(Element::with_text("Name", name))]);
            item.attributes.push(("type".into(), rbf0::Attribute::Str("rage__fwuiPrefabStreamingDependencyResource".into())));
            Node::Element(item)
        };
        let flow = Element::with_children(
            "rage__fwuiFlowBlock",
            vec![
                Node::Element(Element::with_text("ID", "settings_flow")),
                Node::Element(Element::with_children(
                    "Resources",
                    vec![dependency(GENERAL_INFO_ID), dependency("settings_menu/controls/list_items/settings_list_item_value_link")],
                )),
            ],
        );
        let bytes = rbf0::encode(&flow).unwrap();
        assert!(bytes.windows(GENERAL_INFO_ID.len()).any(|w| w == GENERAL_INFO_ID.as_bytes()), "it names the prefab");
        assert!(!is_general_info(&bytes));
        let why = built_from(&bytes, P_COPY).unwrap_err().to_string();
        assert!(why.contains("<rage__fwuiFlowBlock>"), "{why}");
        let mut link = general_info();
        *link.child_mut("Id").unwrap() = Element::with_text("Id", "settings_menu/controls/list_items/settings_list_item_value_link");
        assert!(!is_general_info(&rbf0::encode(&link).unwrap()));
        // The head is the document's own start, up to the Id's NUL.
        let ours = rbf0::encode(&general_info()).unwrap();
        assert_eq!(&ours[..GENERAL_INFO_HEAD.len()], GENERAL_INFO_HEAD.as_slice());
        assert_eq!(GENERAL_INFO_HEAD.len(), 0x34 + GENERAL_INFO_ID.len() + 1);
    }

    /// Offline proof that the page gets the very documents the prefab files
    /// shipped before held: our prefabs built from the title's own
    /// `GeneralInfo` document are those files byte for byte. Needs
    /// `LARP_TEST_GENERALINFO` (the title's entry `000894`, an `.#mt` RBF0
    /// document) and `LARP_TEST_OLD_PREFABS` (the folder with
    /// `larp_generalinfo_copia.rbf0` and `larp_keymap_valor.rbf0`, kept outside
    /// the repository). `cargo test -p larp-hle --lib keymaprow -- --ignored`.
    #[test]
    #[ignore = "needs the title's GeneralInfo document and the old prefab files (LARP_TEST_GENERALINFO, LARP_TEST_OLD_PREFABS)"]
    fn built_from_the_titles_document_is_the_old_prefab_files() {
        let raw_path = std::env::var_os("LARP_TEST_GENERALINFO").expect("LARP_TEST_GENERALINFO: the title's GeneralInfo document (000894)");
        let old = std::path::PathBuf::from(std::env::var_os("LARP_TEST_OLD_PREFABS").expect("LARP_TEST_OLD_PREFABS: the folder of the old .rbf0 files"));
        let raw = std::fs::read(&raw_path).expect("the title's GeneralInfo document reads");
        assert!(is_general_info(&raw), "{} is not the title's GeneralInfo document", std::path::Path::new(&raw_path).display());
        // The codec gives the title's document back as read.
        assert_eq!(rbf0::encode(&rbf0::decode(&raw).unwrap()).as_deref(), Some(raw.as_slice()));
        for i in [P_COPY, P_ROW_DESC] {
            let p = &PREFABS[i];
            let file = old.join(format!("{}.rbf0", p.file));
            let want = std::fs::read(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            let got = built_from(&raw, i).unwrap_or_else(|e| panic!("{}: {e}", p.file));
            if got != want {
                let at = got.iter().zip(&want).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
                panic!("{}: {} bytes built, {} in {}; first difference at {at:#x}", p.file, got.len(), want.len(), file.display());
            }
        }
    }

    #[test]
    fn value_hash() {
        assert_eq!(F_VALUE, 0xf4e5_3011);
    }

    #[test]
    fn errors_name_their_step() {
        let e = RowError::new(4, "no row");
        assert_eq!(e.to_string(), "step 4 (cell events (0x2350ba0)) failed: no row");
        assert_eq!(STEP_NAMES.len(), 9);
    }

    #[test]
    fn cell_names() {
        assert_eq!(slot_by_name(hash_exact("CELL_1")), Some(0));
        assert_eq!(slot_by_name(joaat("CELL_2")), Some(1));
        assert_eq!(slot_by_name(hash_exact("STACK_Cells")), None);
    }

    #[test]
    fn interned_texts_are_kept_and_terminated() {
        let a = interned("Mouse 4");
        assert_eq!(a, interned("Mouse 4"));
        // SAFETY: a leaked, NUL-terminated buffer of ours.
        let s = unsafe { std::ffi::CStr::from_ptr(a as *const c_char) };
        assert_eq!(s.to_str(), Ok("Mouse 4"));
    }

    #[test]
    fn stage_is_zero_without_install() {
        assert_eq!(stage(), 0);
        assert!(!capture_timed_out(Instant::now()));
    }
}
