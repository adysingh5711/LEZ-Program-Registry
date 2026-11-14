// The seal and what it records. Create it only when `localMark` returned a mark: the core has already checked the
// mark's image ID against the live one, and this component trusts that (DESIGN.md pattern rule 4).
// The seal settles from scale 1.06 to 1 once (the one authored motion).
import QtQuick

Item {
    id: s
    required property QtObject theme
    property var mark: null            // { image_id, commit, builder, at_ms }
    implicitHeight: Math.max(seal.height, words.height)
    Accessible.role: Accessible.StaticText
    Accessible.name: "Verified match on this machine"
    onVisibleChanged: if (visible) settle.restart()

    Image {
        id: seal
        width: 72; height: 72
        sourceSize: Qt.size(144, 144)
        source: s.theme.sealImage
        transformOrigin: Item.Center
        NumberAnimation on scale { id: settle; from: 1.06; to: 1; duration: s.theme.motionSeal; easing.type: Easing.OutExpo }
    }
    Column {
        id: words
        anchors { left: seal.right; leftMargin: theme.s4; right: parent.right; verticalCenter: seal.verticalCenter }
        spacing: theme.s1
        Text { text: "Verified match"; color: theme.ok; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
        Text {
            width: parent.width
            text: s.mark ? "Rebuilt on this machine from commit " + s.mark.commit.slice(0, 12) + " with " + s.mark.builder + ", on "
                + new Date(s.mark.at_ms).toISOString().slice(0, 10) + ". The image ID equals the one the loader holds now." : ""
            color: theme.textMuted
            font.pixelSize: theme.sizeBody
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
        }
    }
}
