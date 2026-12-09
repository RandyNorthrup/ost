// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

#version 440
// VideoFrame's quad (src/videonode.cpp): the item's own coordinates (its
// second attribute: the scene graph may move the position into another
// item's coordinates when it batches) go to the fragment shader, which
// places the picture in them.
layout(location = 0) in vec4 qt_VertexPosition;
layout(location = 1) in vec2 qt_VertexTexCoord;
layout(location = 0) out vec2 pos;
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
void main()
{
    pos = qt_VertexTexCoord;
    gl_Position = qt_Matrix * qt_VertexPosition;
}
