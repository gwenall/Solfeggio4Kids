import QtQuick 2.15
Item {
    property string version
    property string title
    property string description
    property string categoryCode
    property bool requiresScore
    property string pluginType
    property int mscoreMajorVersion: 4
    property int mscoreMinorVersion: 5
    property var curScore: ({ scoreName: "A study" })
    property string lastWrittenPath: ""
    property string lastWrittenFormat: ""
    signal run()
    function writeScore(score, path, format) { lastWrittenPath = path; lastWrittenFormat = format; return true }
}
