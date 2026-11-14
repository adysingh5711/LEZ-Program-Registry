// Deployer: solid diamond. Third party: outlined diamond. Both neutral: a kind is not a grade (C-7).
import QtQuick

Badge {
    property string kind: "deployer"
    label: kind === "deployer" ? "Deployer" : "Third party"
    variant: kind === "deployer" ? "solid" : "open"
}
