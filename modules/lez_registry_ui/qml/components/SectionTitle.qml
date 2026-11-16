// A major section of the entry page: the lozenge ornament, then the serif title (and an optional muted count).
// The ornament is above the title and clear of it; no pattern touches the text (ADR-27, DESIGN.md pattern rule 3).
// The count is set in the data face: the display face has old-style numerals that read as letters.
import QtQuick

Column {
    id: s
    required property QtObject theme
    property string text
    property string count: ""
    property color ground: theme.panel      // the surface the ornament sits on (the store page is `page`, the entry page `panel`)
    topPadding: theme.s4
    spacing: theme.s3

    Ornament { theme: s.theme; width: parent.width; ground: s.ground }
    Row {
        spacing: theme.s2
        Text {
            id: title
            text: s.text
            color: theme.text
            font.family: theme.display
            font.pixelSize: theme.sizeH2
            font.weight: Font.DemiBold
        }
        Text {
            visible: s.count !== ""
            y: title.baselineOffset - baselineOffset
            text: s.count
            color: theme.textMuted; font.family: theme.mono; font.pixelSize: theme.sizeData
        }
    }
}
