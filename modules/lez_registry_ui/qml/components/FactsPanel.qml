// The identifiers and times of the open entry: program ID, image ID, author account, loader header, registered, updated. Chain data in
// the data face, PlainText, each with its copy button. From 1000 px the entry page puts it in a column beside the tabs; below that
// it is the end of the Overview tab. One definition, so the two places cannot differ.
import QtQuick
import "../Store.js" as Store

Column {
    id: f
    required property QtObject theme
    property var entry: null
    property bool headerImmutable: false
    width: parent ? parent.width : 0
    spacing: 0
    SectionTitle { theme: f.theme; width: parent.width; text: "Facts" }
    Field { theme: f.theme; label: "Program ID"; copyable: true; value: f.entry ? f.entry.program : ""; mono: true }
    Field { theme: f.theme; label: "Image ID"; copyable: true; value: f.entry ? f.entry.image_id : ""; mono: true }
    Field { theme: f.theme; label: "Author account"; copyable: true; value: f.entry ? f.entry.author : ""; mono: true }
    Field { theme: f.theme; label: "Loader header"; value: f.headerImmutable ? "immutable" : "" }
    Field { theme: f.theme; label: "Registered"; value: f.entry ? Store.stamp(f.entry.registered_at_ms) : ""; mono: true }
    Field { theme: f.theme; label: "Updated"; value: f.entry ? Store.stamp(f.entry.updated_at_ms) + "  (revision " + f.entry.revision + ")" : ""; mono: true }
}
