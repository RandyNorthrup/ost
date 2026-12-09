// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

#version 440
// VideoFrame (src/videonode.cpp): the frame's texture over the item,
// filling it and cropped or fitted inside it (`picture`, the whole frame
// in item coordinates), over letterbox `bars` (premultiplied; clear for
// none), with the item's corners rounded by `radius` (antialiased).
//
// `mode` 0: the texture is the frame's RGBA (straight alpha). 1 and 2: it
// is a 4:2:0 YUV picture as calling::frames packs it (src/calling/
// frames.rs, Yuv), four bytes a texel; `planes` = (width, height, bytes a
// row, rows): the luma's rows, then rows each of a U row (from byte 0)
// and a V row (from the row's middle byte), then (mode 2) an alpha plane
// the luma's size. Each plane is sampled bilinearly here, then converted
// as BT.601 limited range (what OpenH264 decodes and the cameras give),
// as the CPU conversion did.
layout(location = 0) in vec2 pos;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    vec4 picture;
    vec4 bars;
    vec2 size;
    float radius;
    float qt_Opacity;
    vec4 planes;
    float mode;
};
layout(binding = 1) uniform sampler2D frame;

// Byte `bx` of row `row` (whole numbers) of the packed picture.
float byteAt(float bx, float row)
{
    float tx = floor(bx * 0.25);
    vec4 t = texture(frame, vec2((tx + 0.5) * 4.0 / planes.z, (row + 0.5) / planes.w));
    float c = bx - tx * 4.0;
    return c < 0.5 ? t.r : (c < 1.5 ? t.g : (c < 2.5 ? t.b : t.a));
}

// A plane `dims` samples in size, from byte x0 of row y0, sampled
// bilinearly at `p` (in samples, their centres at .5), clamped at its
// edges.
float plane(vec2 p, vec2 dims, float x0, float y0)
{
    vec2 q = clamp(p - 0.5, vec2(0.0), dims - 1.0);
    vec2 i = floor(q);
    vec2 f = q - i;
    vec2 j = min(i + 1.0, dims - 1.0);
    float a = byteAt(x0 + i.x, y0 + i.y);
    float b = byteAt(x0 + j.x, y0 + i.y);
    float c = byteAt(x0 + i.x, y0 + j.y);
    float d = byteAt(x0 + j.x, y0 + j.y);
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

vec4 yuva(vec2 uv)
{
    vec2 dims = planes.xy;
    vec2 cdims = ceil(dims * 0.5);
    float y = plane(uv * dims, dims, 0.0, 0.0);
    float u = plane(uv * dims * 0.5, cdims, 0.0, dims.y);
    float v = plane(uv * dims * 0.5, cdims, planes.z * 0.5, dims.y);
    float a = mode > 1.5 ? plane(uv * dims, dims, 0.0, dims.y + cdims.y) : 1.0;
    // BT.601, limited range: Y 16-235, U and V 16-240 around 128.
    float l = 1.164 * (y - 16.0 / 255.0);
    u -= 128.0 / 255.0;
    v -= 128.0 / 255.0;
    vec3 rgb = vec3(l + 1.596 * v, l - 0.392 * u - 0.813 * v, l + 2.017 * u);
    return vec4(clamp(rgb, 0.0, 1.0), a);
}

void main()
{
    vec2 uv = (pos - picture.xy) / picture.zw;
    vec4 c = bars;
    if (uv.x >= 0.0 && uv.y >= 0.0 && uv.x <= 1.0 && uv.y <= 1.0) {
        // The frame's alpha is straight (a presenter's cut-out camera).
        vec4 t = mode > 0.5 ? yuva(uv) : texture(frame, uv);
        c = vec4(t.rgb * t.a, t.a) + bars * (1.0 - t.a);
    }
    float a = 1.0;
    if (radius > 0.0) {
        vec2 half_size = size * 0.5;
        vec2 q = abs(pos - half_size) - (half_size - vec2(radius));
        float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius;
        a = clamp(0.5 - d, 0.0, 1.0);
    }
    fragColor = c * (a * qt_Opacity);
}
