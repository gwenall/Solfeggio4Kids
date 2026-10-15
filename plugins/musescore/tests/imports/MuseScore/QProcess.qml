import QtQuick 2.15
Item {
    id: process
    objectName: "process"
    property string program: ""
    property var arguments: []
    signal finished(int exitCode, int exitStatus)
    signal errorOccurred(int error)
    function startWithArgs(executable, args) { program = executable; process.arguments = args }
    function kill() {}
}
