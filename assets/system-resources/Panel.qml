import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Commons as Commons
import qs.Ui

Panel {
  id: root
  moduleName: "__USER__.system-resources"
  ipcTarget: "__USER__.system-resources"

  property var statsInfo: ({})
  property int observedFanMax: 6500

  readonly property color fgColor: (root.bar && root.bar.foreground !== undefined)
    ? root.bar.foreground
    : ((root.bar && root.bar.barForeground !== undefined) ? root.bar.barForeground : Commons.Color.foreground)
  readonly property string barFont: (root.bar && root.bar.fontFamily) ? root.bar.fontFamily : Style.font.family

  readonly property int cpuPercent: parseInt(statsInfo["cpu_percent"] || "0", 10) || 0
  readonly property real memUsed: parseFloat(statsInfo["mem_used"] || "0") || 0
  readonly property real memTotal: parseFloat(statsInfo["mem_total"] || "0") || 0
  readonly property int memPercent: parseInt(statsInfo["mem_percent"] || "0", 10) || 0
  readonly property real swapUsed: parseFloat(statsInfo["swap_used"] || "0") || 0
  readonly property real swapTotal: parseFloat(statsInfo["swap_total"] || "0") || 0
  readonly property string load1: statsInfo["load_1"] || "0.00"
  readonly property string load5: statsInfo["load_5"] || "0.00"
  readonly property string load15: statsInfo["load_15"] || "0.00"
  readonly property string cpuCores: statsInfo["cpu_cores"] || "4"
  readonly property string cpuTemp: statsInfo["cpu_temp"] || "--"

  readonly property bool fanAvailable: statsInfo["fan_available"] === "1"
  readonly property int fanRpm: parseInt(statsInfo["fan_rpm"] || "0", 10) || 0
  readonly property int fanMaxRaw: parseInt(statsInfo["fan_max"] || "0", 10) || 0
  readonly property string fanLabel: statsInfo["fan_label"] || "System Fan"
  readonly property int fanCount: parseInt(statsInfo["fan_count"] || "0", 10) || 0
  readonly property string fanSummary: statsInfo["fan_summary"] || ""
  readonly property string powerProfile: statsInfo["power_profile"] || ""

  readonly property int fanScaleMax: fanMaxRaw > 0 ? fanMaxRaw : Math.max(observedFanMax, fanRpm)
  readonly property real fanRatio: fanScaleMax > 0 ? Math.min(1.0, Math.max(0.0, fanRpm / fanScaleMax)) : 0.0
  readonly property color fanBarColor: {
    if (fanRatio > 0.78) return "#ff9eaf" // high: coral
    if (fanRatio > 0.45) return "#f3d38c" // medium: yellow
    return "#94e2d5" // low/quiet: cool teal
  }

  readonly property string fanStatusText: {
    if (fanRpm <= 0) return "Idle"
    if (fanRatio > 0.78) return "High"
    if (fanRatio > 0.45) return "Active"
    return "Quiet"
  }

  readonly property string fanSubtext: {
    var parts = []
    if (fanCount > 1 && fanSummary.length > 0) {
      parts.push(fanSummary)
    } else {
      parts.push(fanLabel + "  ·  " + fanStatusText)
    }
    if (powerProfile.length > 0) {
      parts.push("Profile: " + formatProfile(powerProfile))
    }
    return parts.join("  ·  ")
  }

  readonly property color barCpuColor: {
    if (cpuPercent > 85) return "#ff9eaf" // high: red
    if (cpuPercent >= 50) return "#f3d38c" // medium: yellow
    return root.fgColor // normal
  }

  function formatRpm(rpm) {
    return String(rpm).replace(/\B(?=(\d{3})+(?!\d))/g, ",")
  }

  function formatProfile(profile) {
    var words = String(profile || "").replace(/[-_]+/g, " ").trim().split(/\s+/)
    for (var i = 0; i < words.length; i++) {
      if (words[i].length > 0) {
        words[i] = words[i].charAt(0).toUpperCase() + words[i].slice(1)
      }
    }
    return words.join(" ")
  }

  function refresh() {
    if (!statsProc.running) statsProc.running = true
  }

  function parseKeyValue(raw) {
    var next = {}
    var lines = String(raw || "").split("\n")
    for (var i = 0; i < lines.length; i++) {
      var idx = lines[i].indexOf("\t")
      if (idx <= 0) continue
      next[lines[i].substring(0, idx)] = lines[i].substring(idx + 1).trim()
    }
    return next
  }

  function updateKeyValue(raw) {
    var next = parseKeyValue(raw)
    if (Object.keys(next).length > 0) {
      var rpm = parseInt(next["fan_rpm"] || "0", 10) || 0
      if (rpm > observedFanMax) observedFanMax = rpm
      statsInfo = next
    }
  }

  function launchTaskContainer() {
    actionProc.command = ["omarchy-launch-terminal", "btop"]
    actionProc.running = true
  }

  onOpenedChanged: {
    if (opened) {
      refresh()
    }
  }

  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  readonly property string statsScriptPath: Qt.resolvedUrl("stats.sh").toString().replace("file://", "")

  Process {
    id: statsProc
    command: [root.statsScriptPath]
    stdout: StdioCollector { waitForEnd: true; onStreamFinished: root.updateKeyValue(text) }
  }

  Process {
    id: actionProc
  }

  Timer {
    interval: 2000
    running: root.opened
    repeat: true
    triggeredOnStart: true
    onTriggered: root.refresh()
  }

  Timer {
    interval: 3000
    running: !root.opened
    repeat: true
    triggeredOnStart: true
    onTriggered: root.refresh()
  }

  BarIconButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    foreground: root.barCpuColor
    text: "󰍛"
    slotSize: Style.bar.iconSlot
    tooltipText: "System Resources"
    onPressed: function(b) {
      root.toggle()
    }
  }

  KeyboardPanel {
    id: panel
    anchorItem: button
    owner: root
    bar: root.bar
    open: root.opened
    focusTarget: keyCatcher
    contentWidth: panel.fittedContentWidth(Style.space(360))
    contentHeight: panel.fittedContentHeight(column.implicitHeight)

    PanelKeyCatcher {
      id: keyCatcher
      anchors.fill: parent
      onCloseRequested: root.close()

      Column {
        id: column
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        spacing: Style.space(14)

        // ---------- Hero Section ----------
        Item {
          width: parent.width
          implicitHeight: Math.max(heroIcon.implicitHeight, heroLabels.implicitHeight, heroRight.implicitHeight)

          Text {
            id: heroIcon
            textFormat: Text.PlainText
            text: "󰍛"
            color: root.fgColor
            font.family: root.barFont
            font.pixelSize: Style.font.display
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
          }

          Column {
            id: heroLabels
            anchors.left: heroIcon.right
            anchors.leftMargin: Style.space(14)
            anchors.right: heroRight.left
            anchors.rightMargin: Style.space(10)
            anchors.verticalCenter: parent.verticalCenter
            spacing: Style.space(2)

            Text {
              textFormat: Text.PlainText
              text: "System"
              color: root.fgColor
              font.family: root.barFont
              font.pixelSize: Style.font.title
              font.bold: true
              elide: Text.ElideRight
              width: parent.width
            }

            Text {
              textFormat: Text.PlainText
              text: root.fanAvailable ? "CPU, MEMORY & COOLING" : "CPU & MEMORY LOAD"
              color: Qt.darker(root.fgColor, 1.4)
              font.family: root.barFont
              font.pixelSize: Style.font.caption
              font.bold: true
              font.letterSpacing: 1.2
              elide: Text.ElideRight
              width: parent.width
            }
          }

          Column {
            id: heroRight
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            spacing: Style.space(2)

            Text {
              textFormat: Text.PlainText
              text: root.cpuPercent + "% CPU"
              color: root.fgColor
              font.family: root.barFont
              font.pixelSize: Style.font.title
              font.bold: true
              horizontalAlignment: Text.AlignRight
            }

            Text {
              textFormat: Text.PlainText
              text: root.memPercent + "% RAM"
              color: Qt.darker(root.fgColor, 1.3)
              font.family: root.barFont
              font.pixelSize: Style.font.caption
              font.bold: true
              horizontalAlignment: Text.AlignRight
            }
          }
        }

        // ---------- CPU Load Section ----------
        Column {
          width: parent.width
          spacing: Style.space(6)

          Item {
            width: parent.width
            implicitHeight: cpuLabelText.implicitHeight

            Text {
              id: cpuLabelText
              textFormat: Text.PlainText
              anchors.left: parent.left
              text: "CPU LOAD"
              color: Qt.darker(root.fgColor, 1.4)
              font.family: root.barFont
              font.pixelSize: Style.font.caption
              font.bold: true
              font.letterSpacing: 1.1
            }

            Text {
              textFormat: Text.PlainText
              anchors.right: parent.right
              text: root.cpuPercent + "%"
              color: root.fgColor
              font.family: root.barFont
              font.pixelSize: Style.font.caption
              font.bold: true
            }
          }

          // CPU Progress Track
          Rectangle {
            width: parent.width
            height: Style.space(6)
            radius: Style.space(3)
            color: Qt.rgba(root.fgColor.r, root.fgColor.g, root.fgColor.b, 0.15)

            Rectangle {
              width: parent.width * Math.min(1.0, Math.max(0.0, root.cpuPercent / 100.0))
              height: parent.height
              radius: parent.radius
              color: root.cpuPercent > 85 ? "#ff9eaf" : (root.cpuPercent > 60 ? "#f3d38c" : "#89b4fa")

              Behavior on width {
                NumberAnimation {
                  duration: Style.duration(180)
                  easing.type: Easing.OutCubic
                }
              }
            }
          }

          Text {
            textFormat: Text.PlainText
            text: root.cpuCores + " Cores  ·  Load: " + root.load1 + " " + root.load5 + "  ·  Temp: " + root.cpuTemp + "°C"
            color: Qt.darker(root.fgColor, 1.3)
            font.family: root.barFont
            font.pixelSize: Style.font.caption
            elide: Text.ElideRight
            width: parent.width
          }
        }

        // ---------- RAM Memory Section ----------
        Column {
          width: parent.width
          spacing: Style.space(6)

          Item {
            width: parent.width
            implicitHeight: ramLabelText.implicitHeight

            Text {
              id: ramLabelText
              textFormat: Text.PlainText
              anchors.left: parent.left
              text: "MEMORY (RAM)"
              color: Qt.darker(root.fgColor, 1.4)
              font.family: root.barFont
              font.pixelSize: Style.font.caption
              font.bold: true
              font.letterSpacing: 1.1
            }

            Text {
              textFormat: Text.PlainText
              anchors.right: parent.right
              text: root.memUsed.toFixed(1) + " / " + root.memTotal.toFixed(1) + " GB"
              color: root.fgColor
              font.family: root.barFont
              font.pixelSize: Style.font.caption
              font.bold: true
            }
          }

          // RAM Progress Track
          Rectangle {
            width: parent.width
            height: Style.space(6)
            radius: Style.space(3)
            color: Qt.rgba(root.fgColor.r, root.fgColor.g, root.fgColor.b, 0.15)

            Rectangle {
              width: parent.width * Math.min(1.0, Math.max(0.0, root.memPercent / 100.0))
              height: parent.height
              radius: parent.radius
              color: root.memPercent > 85 ? "#ff9eaf" : (root.memPercent > 70 ? "#f3d38c" : "#a6e3a1")

              Behavior on width {
                NumberAnimation {
                  duration: Style.duration(180)
                  easing.type: Easing.OutCubic
                }
              }
            }
          }

          Text {
            textFormat: Text.PlainText
            text: "Swap: " + root.swapUsed.toFixed(1) + " / " + root.swapTotal.toFixed(1) + " GB"
            color: Qt.darker(root.fgColor, 1.3)
            font.family: root.barFont
            font.pixelSize: Style.font.caption
            elide: Text.ElideRight
            width: parent.width
          }
        }

        // ---------- Fan Speed Section ----------
        Column {
          visible: root.fanAvailable
          width: parent.width
          spacing: Style.space(6)

          Item {
            width: parent.width
            implicitHeight: Math.max(fanLabelRow.implicitHeight, fanRpmText.implicitHeight)

            Row {
              id: fanLabelRow
              anchors.left: parent.left
              anchors.verticalCenter: parent.verticalCenter
              spacing: Style.space(6)

              Canvas {
                id: fanIcon
                readonly property color iconColor: root.fanRpm > 0 ? root.fanBarColor : Qt.darker(root.fgColor, 1.4)
                width: fanLabelText.implicitHeight
                height: fanLabelText.implicitHeight
                anchors.verticalCenter: parent.verticalCenter
                transformOrigin: Item.Center
                antialiasing: true

                onIconColorChanged: requestPaint()
                onWidthChanged: requestPaint()
                onHeightChanged: requestPaint()

                onPaint: {
                  var ctx = getContext("2d")
                  if (!ctx || width <= 0 || height <= 0) return
                  ctx.reset()

                  var cx = width / 2.0
                  var cy = height / 2.0
                  var r = Math.min(width, height) * 0.46

                  ctx.globalCompositeOperation = "source-over"
                  ctx.fillStyle = "rgba("
                    + Math.round(iconColor.r * 255) + ","
                    + Math.round(iconColor.g * 255) + ","
                    + Math.round(iconColor.b * 255) + ","
                    + iconColor.a + ")"
                  for (var i = 0; i < 4; i++) {
                    ctx.save()
                    ctx.translate(cx, cy)
                    ctx.rotate(i * Math.PI / 2.0)
                    ctx.beginPath()
                    ctx.moveTo(0, -r * 0.16)
                    ctx.bezierCurveTo(r * 0.18, -r * 0.95, r * 0.88, -r * 0.92, r * 0.86, -r * 0.34)
                    ctx.bezierCurveTo(r * 0.84, -r * 0.04, r * 0.34, -r * 0.02, r * 0.14, 0)
                    ctx.closePath()
                    ctx.fill()
                    ctx.restore()
                  }

                  ctx.beginPath()
                  ctx.arc(cx, cy, r * 0.24, 0, Math.PI * 2)
                  ctx.fill()

                  ctx.globalCompositeOperation = "destination-out"
                  ctx.beginPath()
                  ctx.arc(cx, cy, r * 0.09, 0, Math.PI * 2)
                  ctx.fill()
                }

                RotationAnimation on rotation {
                  from: 0
                  to: 360
                  duration: Math.max(450, Math.round(2200 - (root.fanRatio * 1650)))
                  loops: Animation.Infinite
                  running: root.opened && root.fanAvailable && root.fanRpm > 0 && Style.duration(1000) > 0
                }
              }

              Text {
                id: fanLabelText
                textFormat: Text.PlainText
                text: "FAN SPEED"
                color: Qt.darker(root.fgColor, 1.4)
                font.family: root.barFont
                font.pixelSize: Style.font.caption
                font.bold: true
                font.letterSpacing: 1.1
                anchors.verticalCenter: parent.verticalCenter
              }
            }

            Text {
              id: fanRpmText
              textFormat: Text.PlainText
              anchors.right: parent.right
              anchors.verticalCenter: parent.verticalCenter
              text: root.formatRpm(root.fanRpm) + " RPM"
              color: root.fgColor
              font.family: root.barFont
              font.pixelSize: Style.font.caption
              font.bold: true
            }
          }

          // Fan Speed Progress Track
          Rectangle {
            width: parent.width
            height: Style.space(6)
            radius: Style.space(3)
            color: Qt.rgba(root.fgColor.r, root.fgColor.g, root.fgColor.b, 0.15)

            Rectangle {
              width: parent.width * root.fanRatio
              height: parent.height
              radius: parent.radius
              color: root.fanBarColor

              Behavior on width {
                NumberAnimation {
                  duration: Style.duration(180)
                  easing.type: Easing.OutCubic
                }
              }
            }
          }

          Text {
            textFormat: Text.PlainText
            text: root.fanSubtext
            color: Qt.darker(root.fgColor, 1.3)
            font.family: root.barFont
            font.pixelSize: Style.font.caption
            elide: Text.ElideRight
            width: parent.width
          }
        }

        // ---------- Launch Task Manager Button ----------
        Rectangle {
          width: parent.width
          height: Style.space(36)
          radius: Style.space(6)
          color: btnArea.containsMouse ? Qt.rgba(root.fgColor.r, root.fgColor.g, root.fgColor.b, 0.15) : Qt.rgba(root.fgColor.r, root.fgColor.g, root.fgColor.b, 0.08)

          Row {
            anchors.centerIn: parent
            spacing: Style.space(8)

            Text {
              textFormat: Text.PlainText
              text: "󰄍"
              color: root.fgColor
              font.family: root.barFont
              font.pixelSize: Style.font.body
            }

            Text {
              textFormat: Text.PlainText
              text: "Open Task Manager (btop)"
              color: root.fgColor
              font.family: root.barFont
              font.pixelSize: Style.font.body
              font.bold: true
            }
          }

          MouseArea {
            id: btnArea
            anchors.fill: parent
            hoverEnabled: true
            onClicked: {
              root.launchTaskContainer()
              root.close()
            }
          }
        }
      }
    }
  }
}
