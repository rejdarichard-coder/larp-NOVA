#ifndef LARP_VIEW_HEAP_LAYOUT_INCLUDED
#define LARP_VIEW_HEAP_LAYOUT_INCLUDED

// The build compiles replacement shaders for both supported host layouts.
// The default is the portable 1,000,000-slot heap. The uncapped variant is
// 2^21 slots. Keep this formula in step with descriptor::host::title_end.
#ifndef LARP_VIEW_HEAP_SIZE
#define LARP_VIEW_HEAP_SIZE 1000000u
#endif

static const uint LARP_NULL_SLOT = LARP_VIEW_HEAP_SIZE - 1u;
static const uint LARP_TITLE_LIMIT = LARP_NULL_SLOT - 1u - (1u << 17u) - (1u << 18u);
static const uint LARP_HEAP_VIEW_SLOT = LARP_TITLE_LIMIT + 1u;

#endif
