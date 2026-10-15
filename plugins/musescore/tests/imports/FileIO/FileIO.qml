import QtQuick 2.15
Item {
    property string source: ""
    function tempPath() { return "/tmp" }
    function homePath() { return "/home/teacher" }
    function exists() { return false }
    function remove() { return true }
    function read() { return JSON.stringify({ score: { warnings: [] } }) }
}
