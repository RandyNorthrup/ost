#version 440
// VideoFrame (src/videonode.cpp): the frame's texture over the item,
// filling it and cropped or fitted inside it (`picture`, the whole frame
// in item coordinates), over letterbox `bars` (premultiplied; clear for
// none), with the item's corners rounded by `radius` (antialiased).
layout(location = 0) in vec2 pos;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    vec4 picture;
    vec4 bars;
    vec2 size;
    float radius;
    float qt_Opacity;
};
layout(binding = 1) uniform sampler2D frame;
void main()
{
    vec2 uv = (pos - picture.xy) / picture.zw;
    vec4 c = bars;
    if (uv.x >= 0.0 && uv.y >= 0.0 && uv.x <= 1.0 && uv.y <= 1.0) {
        // The frame's alpha is straight (a presenter's cut-out camera).
        vec4 t = texture(frame, uv);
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
