"""Debugger helper: show huge fixed-size arrays as groups of 1000 elements.

CodeLLDB sends every child of an expanded variable to VS Code on each step,
so an expanded `[T; 65536]` costs seconds per step. Grouping keeps it instant.
An element's real index is the group's start plus its index inside the group.
"""
import lldb

CHUNK = 1000


class ChunkedArray:
    def __init__(self, valobj, _dict):
        self.valobj = valobj
        self.update()

    def update(self):
        ty = self.valobj.GetType()
        self.elem = ty.GetArrayElementType()
        self.total = ty.GetByteSize() // max(self.elem.GetByteSize(), 1)
        self.addr = self.valobj.GetLoadAddress()
        return False

    def has_children(self):
        return self.total > 0

    def num_children(self):
        return (self.total + CHUNK - 1) // CHUNK

    def get_child_index(self, name):
        try:
            return int(name.lstrip("[").split("..")[0]) // CHUNK
        except ValueError:
            return -1

    def get_child_at_index(self, index):
        if index < 0 or index >= self.num_children():
            return None
        start = index * CHUNK
        count = min(CHUNK, self.total - start)
        return self.valobj.CreateValueFromAddress(
            "[%d..%d]" % (start, start + count - 1),
            self.addr + start * self.elem.GetByteSize(),
            self.elem.GetArrayType(count),
        )


def array_summary(valobj, _dict):
    ty = valobj.GetNonSyntheticValue().GetType()
    elem = ty.GetArrayElementType()
    return "%d items" % (ty.GetByteSize() // max(elem.GetByteSize(), 1))


def __lldb_init_module(debugger, _dict):
    # LLDB names Rust arrays `aoc::a01::Node[65536]` (or `[Node; 65536]` with a
    # Rust-aware LLDB); only match arrays of 10000+ elements.
    debugger.HandleCommand(
        r"type synthetic add -x '(\[|; )[0-9]{5,}\]$' -l lldb_big_arrays.ChunkedArray"
    )
    # Cheap one-line summary for the big arrays and their groups; without it
    # CodeLLDB builds a preview of each group's elements, which is slow.
    debugger.HandleCommand(
        r"type summary add -x '(\[|; )([0-9]{5,}|%d)\]$' -F lldb_big_arrays.array_summary" % CHUNK
    )
