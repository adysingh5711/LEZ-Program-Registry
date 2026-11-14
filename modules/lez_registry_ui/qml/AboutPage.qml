// About: what the registry is, what it contacts, what a match proves. Static text plus the CLI commands for writes (ADR-12).
// The disclosure lines mirror sdk DISCLOSURES; change both together.
import QtQuick
import "components"

Item {
    id: p
    required property Theme theme
    readonly property bool wide: width >= 900
    readonly property var disclosures: [
        { what: "Git forge: clones the source repository to rebuild and verify a program.", off: "--no-git" },
        { what: "crates.io: downloads Rust dependencies during a verification build.", off: "--offline" },
        { what: "Builder image registry: pulls the pinned builder container image.", off: "--builder-local" }
    ]

    Rectangle { anchors.fill: parent; color: theme.panel }

    // Own column for the seal and the guilloche, only where there is room (pattern rule: never behind body text).
    Item {
        id: crest
        visible: p.wide
        x: theme.s6; y: theme.s6
        width: 240; height: p.height - 2 * theme.s6
        clip: true
        Image { x: 0; y: 136; width: 240; height: 240; source: p.theme.patternGuilloche; opacity: 0.8 }
        Image { x: 64; y: 0; width: 112; height: 112; sourceSize: Qt.size(224, 224); source: p.theme.sealImage }
    }

    Flickable {
        id: scroll
        anchors { fill: parent; leftMargin: p.wide ? crest.x + crest.width : 0 }
        contentWidth: width
        contentHeight: body.height + 2 * theme.s6
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: body
            x: Math.max(theme.s5, p.wide ? theme.s6 : (scroll.width - width) / 2)
            y: theme.s6
            width: Math.min(640, scroll.width - 2 * theme.s5)
            spacing: theme.s3

            Image { visible: !p.wide; width: 72; height: 72; sourceSize: Qt.size(144, 144); source: p.theme.sealImage }
            Text { text: "About this registry"; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH1; font.weight: Font.DemiBold }
            Text {
                width: parent.width
                text: "A lookup for programs on LEZ. It shows what program authors and others have registered about a program and checks facts on this machine. It ranks nothing, scores nothing and removes nothing."
                color: theme.text; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap
            }

            Text { text: "Privacy"; topPadding: theme.s4; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Text { width: parent.width; text: "No analytics are collected."; color: theme.text; font.pixelSize: theme.sizeBody }
            Text {
                width: parent.width
                text: "Besides your own sequencer and storage node, these are the only network uses. All are off by default, and each has an off switch."
                color: theme.textMuted; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap
            }
            Column {
                width: parent.width
                Repeater {
                    model: p.disclosures
                    delegate: Item {
                        id: dl
                        required property var modelData
                        width: body.width
                        height: line.implicitHeight + 2 * theme.s2
                        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
                        Text {
                            id: line
                            y: theme.s2
                            width: parent.width
                            text: dl.modelData.what + "  Off: " + dl.modelData.off
                            color: theme.text; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
                        }
                    }
                }
            }

            Text { text: "What a match means"; topPadding: theme.s4; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Text {
                width: parent.width
                text: "A match means the bytecode at the program ID was built from this source with this builder. It does not mean the source is safe. Build scripts and procedural macros run during a build, and the report lists them."
                color: theme.text; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap
            }
            Text {
                width: parent.width
                text: "A verified mark is kept on this machine only. If the live program changes, the mark stops showing. An entry is its author's description, not an endorsement by anyone."
                color: theme.textMuted; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap
            }

            Text { text: "Register or update an entry"; topPadding: theme.s4; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Text {
                width: parent.width
                text: "This app only reads. Writes go through the command line so your signing key stays in your wallet. Replace the placeholders, and add --dry-run to see the fee first."
                color: theme.textMuted; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap
            }
            Text { text: "Register"; topPadding: theme.s2; color: theme.textMuted; font.pixelSize: theme.sizeBody }
            CopyBlock {
                theme: p.theme; width: parent.width; primary: false
                command: "lez-registry register --program <PROGRAM_ID> --author <YOUR_ACCOUNT_ID> --name <NAME> --version <VERSION> --description \"<TEXT>\" --author-label \"<LABEL>\" --source-url <REPO_URL> --commit <COMMIT>"
            }
            Text { text: "Update"; topPadding: theme.s2; color: theme.textMuted; font.pixelSize: theme.sizeBody }
            CopyBlock {
                theme: p.theme; width: parent.width; primary: false
                command: "lez-registry update --program <PROGRAM_ID> --author <YOUR_ACCOUNT_ID> --version <VERSION>"
            }
            Text {
                width: parent.width
                text: "For an entry about a program you did not deploy, add --third-party to either command."
                color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
            }
        }
    }
}
