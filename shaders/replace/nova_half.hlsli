// Water volumetric sort keys, inspired by larpcity/larp 905c80401.
// A plain native cast can change tie rounding and NaN payloads. Round the
// normal mantissa first and pass only exact finite half values to DXIL.
// Preserve the sign independently (including negative zero).
uint f16_bits(float f)
{
    uint x = asuint(f);
    uint a = x & 0x7fffffffu;
    uint sign = (x >> 16u) & 0x8000u;
    uint rounded = (a + 0xfffu + ((a >> 13u) & 1u)) & 0xffffe000u;
    uint normal = clamp(rounded, 0x38800000u, 0x477fe000u);
    uint bits = uint(asuint16(float16_t(asfloat(normal))));
    // At 0.5 one FP32 ULP is 2^-24. This also handles carry to min normal.
    precise float tiny = asfloat(min(a, 0x38800000u)) + 0.5f;
    if (a < 0x38800000u) bits = asuint(tiny) - 0x3f000000u;
    if (a >= 0x477ff000u) bits = 0x7c00u;
    if (a > 0x7f800000u) bits = 0x7e00u | ((a >> 13u) & 0x3ffu);
    return sign | bits;
}
