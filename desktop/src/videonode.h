// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// For video_item.rs's bridge: the scene-graph types its updatePaintNode
// override names. cxx names types at namespace scope, so QQuickItem's
// nested UpdatePaintNodeData gets an alias here.
#pragma once

#include <QtQuick/QQuickItem>
#include <QtQuick/QSGNode>

using UpdatePaintNodeData = QQuickItem::UpdatePaintNodeData;
