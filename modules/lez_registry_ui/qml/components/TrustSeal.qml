// The mark of one verdict (ADR-26). Six verdicts, six silhouettes, so that none relies on colour:
//   match (toothed seal at 56 px, filled lozenge with a tick below) | mismatch (cross) | stale (half filled) |
//   build-failed (bar and dot) | source-unavailable (slash) | unverified (dotted outline).
// `label` is the plain-language state word, supplied by the caller (this component does not choose wording). It is the
// accessible name, and is drawn beside the mark when `showLabel` is set. The toothed seal is for `match` only
// (DESIGN.md pattern rule 4) and settles once from scale 1.06 to 1, the one authored motion: not for a cache answer and not when the host asks for reduced motion.
import QtQuick

Item {
    id: s
    required property QtObject theme
    property string verdict: "unverified"   // match | mismatch | stale | build-failed | source-unavailable | unverified
    property string label: ""
    property int size: theme.sealMd
    property bool showLabel: false
    readonly property var look: ({
        "match": { tone: theme.ok, shape: "solid-check" },
        "mismatch": { tone: theme.danger, shape: "cross" },
        "stale": { tone: theme.caution, shape: "half" },
        "build-failed": { tone: theme.info, shape: "bar-dot" },
        "source-unavailable": { tone: theme.info, shape: "slash" },
        "unverified": { tone: theme.unknown, shape: "dotted" }
    })
    readonly property var cur: look[verdict] || look["unverified"]
    property bool decorative: false          // the caller already names the verdict (the plate): the seal is skipped by screen readers
    property bool neutral: false             // a cache answer: mark and word without a state colour (ADR-28)
    readonly property color tone: neutral ? theme.unknown : cur.tone
    readonly property bool toothed: verdict === "match" && !neutral && size >= theme.sealLg
    implicitWidth: showLabel ? mark.width + theme.s2 + words.implicitWidth : size
    implicitHeight: size
    Accessible.role: Accessible.StaticText
    Accessible.name: label
    Accessible.ignored: decorative

    Item {
        id: mark
        width: s.size; height: s.size
        transformOrigin: Item.Center
        NumberAnimation on scale { id: settle; running: false; from: 1.06; to: 1; duration: s.theme.motionSeal; easing.type: Easing.OutExpo }
        Image {
            visible: s.toothed
            anchors.fill: parent
            sourceSize: Qt.size(s.size * 2, s.size * 2)
            source: s.theme.sealImage
        }
        Mark { visible: !s.toothed; theme: s.theme; variant: s.cur.shape; tone: s.tone; size: s.size }
    }
    // The one authored moment, for a live match only: a cache answer (neutral), a failure and any other verdict stay still, and so does a host that asks for less motion.
    readonly property bool settles: verdict === "match" && !neutral && !theme.reduceMotion
    Component.onCompleted: if (settles) settle.restart()
    onVerdictChanged: if (settles) settle.restart()
    Text {
        id: words
        visible: s.showLabel
        anchors { left: mark.right; leftMargin: s.theme.s2; verticalCenter: mark.verticalCenter }
        text: s.label
        color: s.tone
        font.pixelSize: s.size >= s.theme.sealMd ? s.theme.sizeBody : s.theme.sizeSmall
        textFormat: Text.PlainText
    }
}
