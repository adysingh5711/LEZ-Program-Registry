// The results of the store in Cards mode (ADR-30): one program card per group, in a wrapping grid of floor(width / cardMinWidth) columns.
// Under theme.compactWidth it is one column of compact rows, as a shelf. All of them are shown: no "See all", no paging.
import QtQuick

Flow {
    id: g
    required property QtObject theme
    property var groups: []                  // Store.group(...) elements, already in the order to draw
    property var icons: null
    property bool fromCache: false
    property string selectedProgram: ""
    signal opened(string program)
    readonly property bool compact: width < theme.compactWidth
    readonly property int gap: theme.s3
    readonly property int cols: compact ? 1 : Math.max(1, Math.floor((width + gap) / (theme.cardMinWidth + gap)))
    spacing: compact ? 0 : gap
    Repeater {
        model: g.groups
        ProgramCard {
            required property var modelData
            theme: g.theme
            group: modelData
            icons: g.icons
            fromCache: g.fromCache
            compact: g.compact
            selected: g.selectedProgram !== "" && modelData.program === g.selectedProgram
            width: g.compact ? g.width : Math.floor((g.width - (g.cols - 1) * g.gap) / g.cols)
            onActivated: function (program) { g.opened(program) }
        }
    }
}
