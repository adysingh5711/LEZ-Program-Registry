// A shelf of the store home (ADR-30): the ornament and the serif title with its count, one muted line that prints the rule that
// fills it, then one row of cards and "See all (n)". No carousel, no arrows, no scrolling sideways.
// A wide shelf (from theme.compactWidth) is a wrapping grid of floor(width / cardMinWidth) columns and shows one row. Under it the
// shelf is one column of compact rows and shows three. `shelf` is one element of Store.shelves(groups): { id, title, rule, groups, count }.
import QtQuick

Column {
    id: s
    required property QtObject theme
    required property var shelf
    property var icons: null
    property bool fromCache: false
    property string selectedProgram: ""      // the open program (split layout): its card is the filled one
    property int maxRows: 1                  // a shelf shows one row; a page that wants more says so
    signal opened(string program)
    signal seeAll(string shelfId)

    readonly property bool compact: width < theme.compactWidth
    readonly property int gap: theme.s3
    readonly property int cols: compact ? 1 : Math.max(1, Math.floor((width + gap) / (theme.cardMinWidth + gap)))
    readonly property var shown: shelf.groups.slice(0, maxRows * (compact ? 3 : cols))
    readonly property bool more: shelf.count > shown.length
    spacing: theme.s3
    Accessible.role: Accessible.Grouping   // a shelf is a group named by its title and count; its rule line and cards are read inside it
    Accessible.name: shelf.title + ", " + shelf.count + (shelf.count === 1 ? " program" : " programs")

    SectionTitle { theme: s.theme; width: parent.width; text: s.shelf.title; count: String(s.shelf.count); ground: s.theme.page }
    Text {
        width: parent.width
        text: s.shelf.rule
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: theme.textMuted
        font.pixelSize: theme.sizeSmall
    }
    Text {   // an empty shelf that is kept (Verified on this machine): one line and the command, never a blank gap
        visible: s.shelf.count === 0
        width: parent.width
        text: "Nothing here yet. Run lez-registry verify <program id> on this machine to fill it."
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: theme.textMuted
        font.pixelSize: theme.sizeBody
    }
    Flow {
        width: parent.width
        spacing: s.compact ? 0 : s.gap
        Repeater {
            model: s.shown
            ProgramCard {
                required property var modelData
                theme: s.theme
                group: modelData
                icons: s.icons
                fromCache: s.fromCache
                compact: s.compact
                selected: s.selectedProgram !== "" && modelData.program === s.selectedProgram
                width: s.compact ? s.width : Math.floor((s.width - (s.cols - 1) * s.gap) / s.cols)
                onActivated: function (program) { s.opened(program) }
            }
        }
    }
    Action {
        visible: s.more
        theme: s.theme
        link: true; flat: true; bordered: false
        text: "See all (" + s.shelf.count + ")"
        Accessible.name: "See all " + s.shelf.count + (s.shelf.count === 1 ? " program" : " programs") + " under " + s.shelf.title
        onTriggered: s.seeAll(s.shelf.id)
    }
}
