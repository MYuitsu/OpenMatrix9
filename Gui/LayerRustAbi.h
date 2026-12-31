// SPDX-License-Identifier: LGPL-2.1-or-later
#pragma once
#include <cstddef>
#include <cstdint>

// Schema 1. UTF-8 spans are readable only for a call; result bytes are copied
// into caller-owned buffers without NUL. No Rust/native internal pointer escapes.
struct LamynusLayerByteView { const unsigned char* data; std::size_t len; };
struct LamynusLayerView {
    LamynusLayerByteView id, parent, name, path;
    unsigned char rgb[3], locked, visible;
    std::int8_t persistent_locked, persistent_visible;
    unsigned char reserved;
};
struct LamynusLayerObjectView {
    LamynusLayerByteView id, layer;
    unsigned char rgb[3], locked, visible, color_source, reserved[2];
};
struct LamynusLayerLegacyObjectView {
    LamynusLayerByteView id,path;
    unsigned char rgb[3],locked,visible,path_present,reserved[2];
};
static_assert(sizeof(LamynusLayerLegacyObjectView)==40);
struct LamynusLayerSnapshotView {
    std::uint32_t version, reserved;
    LamynusLayerByteView document;
    std::uint64_t generation;
    LamynusLayerByteView active;
    const LamynusLayerView* layers;
    std::size_t layer_count;
    const LamynusLayerObjectView* objects;
    std::size_t object_count;
};
struct LamynusLayerEffective { unsigned char rgb[3], locked, visible, selectable, snap_eligible, reserved; };
struct LamynusLayerCounts { std::size_t layer_count, object_count; std::uint64_t generation; std::size_t active_layer_index; };
struct LamynusLayerInfo {
    unsigned char rgb[3], locked, visible;
    std::int8_t persistent_locked, persistent_visible;
    unsigned char reserved;
};
struct LamynusLayerObjectInfo { unsigned char rgb[3], locked, visible, color_source, reserved[2]; };
struct LamynusLayerClipboardInfo {
    std::uint32_t version, evidence, scope, geometry_version;
    std::uint64_t geometry_length, metadata_length;
};
struct LamynusLayerGeometryBindingView { LamynusLayerByteView physical, source; };
static_assert(sizeof(LamynusLayerClipboardInfo) == 32);
static_assert(sizeof(LamynusLayerEffective) == 8);
static_assert(sizeof(LamynusLayerInfo) == 8);
static_assert(sizeof(LamynusLayerObjectInfo) == 8);

extern "C" {
// Version1 per-layer native presence witness; fields -1 unset, 0 false, 1 true.
std::uint32_t lamynus_layer_native_persistent_encode(unsigned char child,unsigned char locked,unsigned char visible,std::int8_t persistent_locked,std::int8_t persistent_visible,unsigned char*,std::size_t,std::size_t*);
std::uint32_t lamynus_layer_native_persistent_decode(unsigned char child,unsigned char locked,unsigned char visible,LamynusLayerByteView,LamynusLayerInfo*);
// Return 0 on success; LayerError values 1..17 otherwise. Create outputs reset
// to 0 on error. Every snapshot/plan/binding handle must use its own free function.
// Clipboard size kinds: 1 geometry, 2 metadata. Scope1 Selected, scope2 Session.
// Prepare stores only metadata; bytes queries/copies never rehash geometry.
std::uint32_t lamynus_layer_clipboard_check_size(std::uint32_t, std::size_t);
std::uint32_t lamynus_layer_clipboard_check_backup(std::size_t bytes, std::size_t formats);
unsigned char lamynus_layer_clipboard_rollback_owned(std::uint32_t before, std::uint32_t published, std::uint32_t current);
std::uint32_t lamynus_layer_clipboard_prepare(std::uint64_t, std::uint32_t, LamynusLayerByteView, std::uint64_t*);
std::uint32_t lamynus_layer_clipboard_bytes(std::uint64_t, unsigned char*, std::size_t, std::size_t*);
std::uint32_t lamynus_layer_clipboard_free(std::uint64_t);
// Evidence1 native-only (snapshot0, scope0), evidence2 extended. Present metadata
// must match exact geometry bytes; no downgrade on error. Outputs reset on error.
// Native SDK parsing and object bindings are required before document mutation.
std::uint32_t lamynus_layer_clipboard_receive(LamynusLayerByteView, LamynusLayerByteView, unsigned char, std::uint64_t*, LamynusLayerClipboardInfo*);
// Native facts from the digest-verified archive. Missing/duplicate tags reject.
// Returns a snapshot whose object IDs match the prepared physical geometry IDs.
std::uint32_t lamynus_layer_clipboard_bind_objects(std::uint64_t, const LamynusLayerGeometryBindingView*, std::size_t, std::uint64_t*);
// Detached retained archive palette + exact selected object bindings. Destination
// snapshot contains no objects; returned snapshot owns source context/physical IDs.
std::uint32_t lamynus_layer_retained_overlay(std::uint64_t, std::uint64_t, const LamynusLayerGeometryBindingView*, std::size_t, std::uint64_t*);
// Full palette plus exact portable object subset; original IDs/context retained.
std::uint32_t lamynus_layer_snapshot_subset(std::uint64_t,const LamynusLayerByteView*,std::size_t,std::uint64_t*);
// Native-verified helper IDs only; semantic inventory, no geometry deletion.
// Preserves generation/palette/active and resets output on invalid input.
std::uint32_t lamynus_layer_snapshot_filter_metadata(std::uint64_t,const LamynusLayerByteView*,std::size_t,std::uint64_t*);
std::uint32_t lamynus_layer_snapshot_create(const LamynusLayerSnapshotView*, std::uint64_t*);
// Native archive compatibility only: normalize legacy embedded path leaf names.
// Canonical snapshots and JSON always validate strictly without implicit repair.
std::uint32_t lamynus_layer_snapshot_create_native(const LamynusLayerSnapshotView*, std::uint64_t*);
std::uint32_t lamynus_layer_snapshot_free(std::uint64_t);
// Owned versioned JSON envelope, geometry-free. Unknown fields/version reject.
std::uint32_t lamynus_layer_snapshot_from_json(LamynusLayerByteView, std::uint64_t*);
std::uint32_t lamynus_layer_snapshot_json(std::uint64_t, unsigned char*, std::size_t, std::size_t*);
std::uint32_t lamynus_layer_snapshot_effective(std::uint64_t, LamynusLayerByteView, LamynusLayerEffective*);
// Operation: 1 edit, 2 transform, 3 delete, 4 assign(destination layer ID), 5 export.
std::uint32_t lamynus_layer_snapshot_can_mutate(std::uint64_t, const LamynusLayerByteView*, std::size_t, std::uint32_t, LamynusLayerByteView);
std::uint32_t lamynus_layer_snapshot_counts(std::uint64_t, LamynusLayerCounts*);
std::uint32_t lamynus_layer_snapshot_layer(std::uint64_t, std::size_t, LamynusLayerInfo*);
std::uint32_t lamynus_layer_snapshot_object(std::uint64_t, std::size_t, LamynusLayerObjectInfo*);
// kind 0 document/active (fields0/1), 1 layer ID/parent/name/path (fields0..3),
// 2 object ID/layer (fields0/1). BufferTooSmall returns required UTF-8 byte count.
std::uint32_t lamynus_layer_snapshot_text(std::uint64_t, std::uint32_t, std::size_t, std::uint32_t, unsigned char*, std::size_t, std::size_t*);
// Scope1 selected (count0 is palette-only), scope2 session requires count0.
std::uint32_t lamynus_layer_plan_receive(std::uint64_t, std::uint64_t, std::uint32_t, const LamynusLayerByteView*, std::size_t, std::uint64_t*);
// Strict command JSON: set_current, assign, set_locked, set_visible, set_color.
// Returns the same owned before/after plan type as receive; no geometry in Rust.
std::uint32_t lamynus_layer_document_plan(std::uint64_t, LamynusLayerByteView, std::uint64_t*);
std::uint32_t lamynus_layer_document_default(LamynusLayerByteView,std::uint64_t*);
std::uint32_t lamynus_layer_document_legacy(LamynusLayerByteView,const LamynusLayerLegacyObjectView*,std::size_t,std::uint64_t*);
std::uint32_t lamynus_layer_document_reconcile(std::uint64_t,const LamynusLayerLegacyObjectView*,std::size_t,std::uint64_t*);
// IDs require strict native legacy-output ownership; facts contain own flags/RGB,
// no paths. Rust rejects unknown/mismatched IDs and preserves canonical palette.
std::uint32_t lamynus_layer_document_refresh_verified_legacy(std::uint64_t,const LamynusLayerByteView*,std::size_t,const LamynusLayerLegacyObjectView*,std::size_t,std::uint64_t*);
std::uint32_t lamynus_layer_document_observed(std::uint64_t,const LamynusLayerByteView*,std::size_t,std::uint64_t*);
// Geometry-free panel with cached Rust effective flags; caller owns UTF-8 bytes.
std::uint32_t lamynus_layer_document_panel(std::uint64_t,unsigned char*,std::size_t,std::size_t*);
std::uint32_t lamynus_layer_document_text(std::uint64_t,LamynusLayerByteView,const LamynusLayerByteView*,std::size_t,std::uint64_t*);
std::uint32_t lamynus_layer_plan_free(std::uint64_t);
std::uint32_t lamynus_layer_plan_validate(std::uint64_t, std::uint64_t);
std::uint32_t lamynus_layer_plan_after_snapshot(std::uint64_t, std::uint64_t*);
// kind1 layer mapping, kind2 object mapping; source input is an ID, never a path.
std::uint32_t lamynus_layer_plan_map(std::uint64_t, std::uint32_t, LamynusLayerByteView, unsigned char*, std::size_t, std::size_t*);
}
