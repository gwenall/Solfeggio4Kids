import QtQuick 2.15
import QtTest 1.2
import ".." as Integration

TestCase {
    name: "Solfeggio4KidsPlugin"
    when: windowShown
    Component { id: component; Integration.Solfeggio4Kids {} }
    property var plugin
    function init() { plugin = createTemporaryObject(component, this); verify(plugin !== null); plugin.run() }
    function test_musicxml_and_shell_free_arguments() {
        findChild(plugin, "outputPath").text = "/tmp/A score $(literal); 'notes'.pdf"
        plugin.exportScore()
        verify(plugin.busy)
        compare(plugin.lastWrittenFormat, "musicxml")
        verify(plugin.lastWrittenPath.endsWith(".musicxml"))
        var process = findChild(plugin, "process")
        compare(process.program, "solfeggio4kids")
        compare(process.arguments[0], "convert")
        compare(process.arguments[5], "/tmp/A score $(literal); 'notes'.pdf")
        verify(process.arguments.indexOf("--error-report") !== -1)
        process.finished(0, 0)
        verify(!plugin.busy)
        verify(!plugin.failed)
        verify(plugin.status.indexOf("PDF saved") !== -1)
        compare(plugin.temporaryBase, "")
    }
    function test_invalid_output_does_not_start_converter() {
        findChild(plugin, "outputPath").text = "/tmp/wrong.png"
        plugin.exportScore()
        verify(plugin.failed)
        verify(!plugin.busy)
        compare(findChild(plugin, "process").program, "")
    }
    function test_process_start_failure() {
        plugin.exportScore()
        findChild(plugin, "process").errorOccurred(0)
        verify(plugin.failed)
        verify(!plugin.busy)
        verify(plugin.status.indexOf("full path") !== -1)
    }
    function test_pdf_url_escapes_spaces_and_reserved_characters() {
        compare(plugin.localUrl("/tmp/été #1.pdf"), "file:///tmp/%C3%A9t%C3%A9%20%231.pdf")
    }
}
