// SPDX-License-Identifier: GPL-3.0-or-later
// MuseScore Studio 4.4+ (Qt 6). MusicXML -> the same Rust/LilyPond pipeline as CLI/desktop.
import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15
import MuseScore 3.0
import FileIO 3.0

MuseScore {
    id: plugin
    version: "0.1.0"
    title: "Solfeggio4Kids · coloured PDF"
    description: "Export the current score as a coloured educational PDF using the offline Solfeggio4Kids engine."
    categoryCode: "composing-arranging-tools"
    requiresScore: true
    pluginType: "dialog"
    width: 640
    height: 580

    property bool busy: false
    property string temporaryBase: ""
    property string status: "Your written notes, accidentals and voices go directly to the shared engraving engine."
    property string exportedPdf: ""
    property bool failed: false

    // Use the host Qt palette so native light/dark changes propagate to the dialog.
    SystemPalette { id: hostPalette; colorGroup: SystemPalette.Active }

    FileIO { id: io }
    QProcess { id: renderer }

    function localUrl(path) {
        return "file://" + (path.charAt(0) === "/" ? "" : "/") + path.split("/").map(encodeURIComponent).join("/")
    }
    function cleanup() {
        if (!temporaryBase) return
        for (var i = 0; i < 3; i++) {
            io.source = temporaryBase + [".musicxml", ".json", ".error.json"][i]
            if (io.exists()) io.remove()
        }
        temporaryBase = ""
    }
    function finish(exitCode) {
        if (!busy) return
        deadline.stop()
        busy = false
        failed = exitCode !== 0
        if (!failed) {
            io.source = temporaryBase + ".json"
            try {
                var report = JSON.parse(io.read())
                if (!report.score) throw new Error("Missing score report")
                var warnings = report.score.warnings || []
                status = "PDF saved to " + exportedPdf
                for (var i = 0; i < warnings.length; i++) status += "\n\n" + warnings[i].message
            } catch (error) {
                failed = true
                status = "The CLI did not produce a valid report. Check the executable path and installed Solfeggio4Kids version."
            }
        } else {
            io.source = temporaryBase + ".error.json"
            try { status = JSON.parse(io.read()).error }
            catch (error) { status = "Conversion failed. Check the CLI and LilyPond installation, then run the conversion in a terminal for details." }
        }
        cleanup()
    }
    function exportScore() {
        failed = false
        exportedPdf = ""
        var output = outputPath.text.trim()
        if (!output || !output.toLowerCase().endsWith(".pdf")) {
            failed = true; status = "Enter a complete output path ending in .pdf."; return
        }
        if (!executable.text.trim()) { failed = true; status = "Choose the Solfeggio4Kids executable."; return }
        io.source = output
        if (io.exists() && !overwrite.checked) { failed = true; status = "This PDF already exists. Choose another name or allow replacement."; return }
        temporaryBase = io.tempPath() + "/solfeggio4kids-" + Date.now() + "-" + Math.floor(Math.random() * 1000000000)
        // Export notation, never MIDI: no guessed enharmonic spelling or quantization.
        if (!writeScore(curScore, temporaryBase + ".musicxml", "musicxml")) {
            failed = true; status = "MuseScore could not export MusicXML. Save your score and try again."; cleanup(); return
        }
        var args = ["convert", temporaryBase + ".musicxml", "--profile", profile.text.trim() || "first-steps",
                    "--output", output, "--report", temporaryBase + ".json", "--error-report", temporaryBase + ".error.json"]
        if (svg.checked) args.push("--also-svg")
        busy = true
        exportedPdf = output
        status = "Engraving your score locally…"
        deadline.start()
        renderer.startWithArgs(executable.text.trim(), args)
    }

    Connections {
        target: renderer
        function onFinished(exitCode, exitStatus) { plugin.finish(exitCode) }
        function onErrorOccurred(error) {
            if (!plugin.busy) return
            plugin.failed = true
            plugin.status = "Could not start the converter. Enter the full path to the installed solfeggio4kids executable."
            plugin.busy = false
            deadline.stop()
            plugin.cleanup()
        }
    }
    Timer {
        id: deadline
        interval: 350000
        onTriggered: {
            renderer.kill()
            plugin.finish(1)
            plugin.status = "Conversion exceeded the time limit. Try fewer measures or a more compact layout."
        }
    }
    onRun: {
        if (mscoreMajorVersion !== 4 || mscoreMinorVersion < 4) {
            failed = true
            status = "This plugin requires MuseScore Studio 4.4 or newer in the 4.x series."
            exportButton.enabled = false
            return
        }
        var safeName = (curScore.scoreName || "score").replace(/[\\/:*?"<>|]/g, "-")
        outputPath.text = io.homePath() + "/" + safeName + "-coloured.pdf"
    }
    Component.onDestruction: { if (busy) renderer.kill(); cleanup() }

    Rectangle {
        anchors.fill: parent
        color: hostPalette.window
        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 26
            spacing: 12
            Label { text: "Solfeggio4Kids"; color: hostPalette.windowText; font.pixelSize: 26; font.bold: true }
            Label { text: "A little colour. A clearer score."; color: hostPalette.windowText; font.pixelSize: 15 }
            Row {
                spacing: 7
                Repeater {
                    model: ["#E94B4B", "#F29135", "#F2D235", "#80583D", "#429963", "#9164AC", "#387BD0"]
                    Rectangle { required property string modelData; width: 22; height: 10; radius: 5; color: modelData }
                }
            }
            Label { text: "Converter executable"; color: hostPalette.windowText; font.bold: true }
            TextField { id: executable; objectName: "executable"; text: "solfeggio4kids"; placeholderText: "/home/you/.cargo/bin/solfeggio4kids"; Layout.fillWidth: true; enabled: !plugin.busy; selectByMouse: true }
            RowLayout {
                Layout.fillWidth: true
                Label { text: "Profile"; color: hostPalette.windowText; font.bold: true }
                TextField { id: profile; objectName: "profile"; text: "first-steps"; Layout.fillWidth: true; enabled: !plugin.busy; selectByMouse: true }
            }
            Label { text: "Save PDF to"; color: hostPalette.windowText; font.bold: true }
            TextField { id: outputPath; objectName: "outputPath"; Layout.fillWidth: true; enabled: !plugin.busy; selectByMouse: true }
            RowLayout {
                CheckBox { id: svg; text: "Also save vector SVG"; checked: true; enabled: !plugin.busy }
                CheckBox { id: overwrite; text: "Replace existing PDF"; enabled: !plugin.busy }
            }
            ScrollView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                TextArea { text: plugin.status; readOnly: true; selectByMouse: true; wrapMode: TextEdit.Wrap; color: plugin.failed ? (hostPalette.base.hslLightness < 0.5 ? "#ffb4ab" : "#a52d35") : hostPalette.text; background: Rectangle { color: hostPalette.base; radius: 8 } }
            }
            RowLayout {
                Layout.fillWidth: true
                BusyIndicator { running: plugin.busy; visible: plugin.busy; implicitWidth: 30; implicitHeight: 30 }
                Item { Layout.fillWidth: true }
                Button { text: "Open PDF"; visible: !plugin.busy && !plugin.failed && plugin.exportedPdf !== ""; onClicked: Qt.openUrlExternally(plugin.localUrl(plugin.exportedPdf)) }
                Button { id: exportButton; text: plugin.busy ? "Engraving…" : "Generate coloured PDF"; enabled: !plugin.busy; highlighted: true; onClicked: plugin.exportScore() }
            }
        }
    }
}
