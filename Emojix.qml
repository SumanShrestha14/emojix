import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick
import qs.Commons
import qs.Commons as Commons
import qs.Ui

Item {
  id: root

  property var shell: null
  property var manifest: null

  readonly property string pluginDir: {
    var url = Qt.resolvedUrl(".").toString()
    if (url.indexOf("file://") === 0) url = url.slice(7)
    if (url.length > 1 && url.charAt(url.length - 1) === "/") url = url.slice(0, -1)
    return url
  }
  readonly property string engineBin: pluginDir + "/bin/emojix-core"
  readonly property string ensureBinScript: pluginDir + "/bin/emojix-ensure-bin"
  readonly property string insertScript: pluginDir + "/bin/emojix-insert"

  property bool opened: false
  property string filterText: ""
  property string activeCategory: "all"
  property int selectedIndex: 0
  property bool cursorActive: true
  property var filteredEmojis: []
  property bool engineReady: false
  property string engineError: ""

  readonly property var categories: [
    { id: "all", icon: "✦", labelKey: "category.all" },
    { id: "recent", icon: "🕒", labelKey: "category.recent" },
    { id: "smileys", icon: "😀", labelKey: "category.smileys" },
    { id: "people", icon: "👋", labelKey: "category.people" },
    { id: "animals", icon: "🐻", labelKey: "category.animals" },
    { id: "food", icon: "🍔", labelKey: "category.food" },
    { id: "travel", icon: "✈️", labelKey: "category.travel" },
    { id: "activities", icon: "⚽", labelKey: "category.activities" },
    { id: "objects", icon: "💡", labelKey: "category.objects" },
    { id: "symbols", icon: "❤️", labelKey: "category.symbols" },
    { id: "flags", icon: "🏁", labelKey: "category.flags" }
  ]

  // Shares Omarchy's [menu] surface tokens so Emojix follows the active theme.
  property color background: Commons.Color.menu.background
  property color foreground: Commons.Color.menu.text
  property color border: Commons.Color.menu.border
  property var borderSpec: Border.surfaceSpec("menu", "border", border, Math.max(1, Style.space(2)))
  property color scrim: Commons.Color.menu.scrim
  property color selectedBackground: Commons.Color.menu.selectedBackground
  property color selectedText: Commons.Color.menu.selectedText
  readonly property int cornerRadius: Style.cornerRadius
  property string fontFamily: Style.font.menuFamily
  property int contentMargin: Style.spacing.panelPadding
  property int headerHeight: Math.max(Style.space(34), Style.font.title + Style.spacing.controlPaddingY * 2)
  property int categoryBarHeight: Style.space(34)
  property int footerHeight: Style.space(26)
  property int contentSpacing: Style.spacing.sm
  property int cardWidth: Math.min(Style.space(440), panel.width - Style.gapsOut * 2)
  property int cardHeight: Math.min(Style.space(540), panel.height - Style.gapsOut * 2)

  property int cellWidth: Math.max(Style.space(44), Style.font.display + Style.spacing.md)
  property int cellHeight: Math.max(Style.space(44), Style.font.display + Style.spacing.md)
  property int columns: Math.max(1, Math.floor((cardWidth - contentMargin * 2) / cellWidth))

  Commons.Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  Component.onCompleted: {
    ensureProcess.running = true
  }

  function open(payloadJson) {
    root.opened = true
    root.filterText = ""
    root.selectedIndex = 0
    root.cursorActive = true
    if (!engineProcess.running && !ensureProcess.running) {
      ensureProcess.running = true
    } else if (root.engineReady) {
      root.requestQuery()
    }
    Qt.callLater(function() { keyCatcher.forceActiveFocus() })
  }

  function close() {
    root.opened = false
  }

  function dismiss() {
    root.opened = false
    if (root.shell && typeof root.shell.hide === "function")
      root.shell.hide((root.manifest && root.manifest.id) || "suman.emojix")
  }

  function toggle() {
    if (root.opened) root.dismiss()
    else root.open("{}")
  }

  function requestQuery() {
    if (!engineProcess.running) return
    var payload = JSON.stringify({
      op: "query",
      q: root.filterText,
      cat: root.activeCategory,
      limit: 400
    })
    engineProcess.write(payload + "\n")
  }

  function recordUsage(emoji) {
    if (!engineProcess.running || !emoji) return
    engineProcess.write(JSON.stringify({ op: "record", e: emoji }) + "\n")
  }

  function handleEngineLine(line) {
    var trimmed = String(line || "").trim()
    if (!trimmed) return
    try {
      var msg = JSON.parse(trimmed)
      if (msg && msg.ok && Array.isArray(msg.items)) {
        pointerGate.reset()
        root.filteredEmojis = msg.items
        if (msg.items.length === 0) root.selectedIndex = 0
        else if (root.selectedIndex >= msg.items.length) root.selectedIndex = msg.items.length - 1
        else if (root.selectedIndex < 0) root.selectedIndex = 0
        root.cursorActive = msg.items.length > 0
        Qt.callLater(function() {
          if (root.filteredEmojis.length > 0)
            resultGrid.positionViewAtIndex(root.selectedIndex, GridView.Contain)
        })
      }
    } catch (e) {
      console.warn("Emojix: failed to parse engine response:", e)
    }
  }

  function setFilter(nextFilter) {
    root.filterText = nextFilter
    root.selectedIndex = 0
    root.cursorActive = true
    root.requestQuery()
  }

  function setCategory(catId) {
    if (root.activeCategory === catId) return
    root.activeCategory = catId
    root.selectedIndex = 0
    root.cursorActive = true
    root.requestQuery()
  }

  function cycleCategory(delta) {
    var idx = 0
    for (var i = 0; i < categories.length; i++) {
      if (categories[i].id === root.activeCategory) {
        idx = i
        break
      }
    }
    var next = (idx + delta + categories.length) % categories.length
    setCategory(categories[next].id)
  }

  function select(delta) {
    var count = root.filteredEmojis.length
    if (count === 0) return
    pointerGate.reset()
    if (!cursorActive) {
      cursorActive = true
      selectedIndex = delta < 0 ? count - 1 : 0
    } else {
      selectedIndex = (selectedIndex + delta + count) % count
    }
    resultGrid.positionViewAtIndex(selectedIndex, GridView.Contain)
  }

  function selectRow(delta) {
    var count = root.filteredEmojis.length
    if (count === 0) return
    pointerGate.reset()
    if (!cursorActive) {
      cursorActive = true
      selectedIndex = delta < 0 ? count - 1 : 0
      resultGrid.positionViewAtIndex(selectedIndex, GridView.Contain)
      return
    }
    var newIndex = selectedIndex + delta * columns
    if (newIndex < 0) newIndex = 0
    if (newIndex >= count) newIndex = count - 1
    selectedIndex = newIndex
    resultGrid.positionViewAtIndex(selectedIndex, GridView.Contain)
  }

  function selectPage(delta) {
    var count = root.filteredEmojis.length
    if (count === 0) return
    pointerGate.reset()
    if (!cursorActive) {
      cursorActive = true
      selectedIndex = delta < 0 ? count - 1 : 0
      resultGrid.positionViewAtIndex(selectedIndex, GridView.Contain)
      return
    }
    var visibleRows = Math.max(1, Math.floor(resultGrid.height / cellHeight))
    var newIndex = selectedIndex + delta * columns * visibleRows
    if (newIndex < 0) newIndex = 0
    if (newIndex >= count) newIndex = count - 1
    selectedIndex = newIndex
    resultGrid.positionViewAtIndex(selectedIndex, GridView.Contain)
  }

  function activateIndex(index, copyOnly) {
    if (index < 0 || index >= root.filteredEmojis.length) return
    var item = root.filteredEmojis[index]
    if (!item || !item.e) return
    root.applySelected(item.e, copyOnly)
  }

  function applySelected(emoji, copyOnly) {
    if (!emoji) return
    root.recordUsage(emoji)
    root.dismiss()
    if (copyOnly) {
      Quickshell.execDetached([root.insertScript, "--copy-only", emoji])
    } else {
      Quickshell.execDetached([root.insertScript, emoji])
    }
  }

  Process {
    id: ensureProcess
    command: [root.ensureBinScript]
    onExited: function(exitCode) {
      if (exitCode === 0) {
        root.engineError = ""
        engineProcess.running = true
      } else {
        root.engineReady = false
        root.engineError = strings.t("status.buildError")
      }
    }
  }

  Process {
    id: engineProcess
    command: [root.engineBin, "--serve"]
    stdinEnabled: true
    onStarted: {
      root.engineReady = true
      root.engineError = ""
      root.requestQuery()
    }
    onExited: function(exitCode) {
      root.engineReady = false
      if (exitCode !== 0 && root.opened) {
        root.engineError = strings.t("status.buildError")
      }
    }
    stdout: SplitParser {
      onRead: function(line) {
        root.handleEngineLine(line)
      }
    }
  }

  PointerMoveGate {
    id: pointerGate
    referenceItem: card
  }

  OverlayWindow {
    id: panel
    shown: root.opened
    WlrLayershell.namespace: "omarchy-emojis"

    Rectangle {
      anchors.fill: parent
      color: root.scrim
    }

    MouseArea {
      anchors.fill: parent
      onClicked: root.dismiss()
    }

    BorderSurface {
      id: card
      width: root.cardWidth
      height: root.cardHeight
      radius: root.cornerRadius
      anchors.centerIn: parent
      color: root.background
      borderSpec: root.borderSpec
      padding: root.contentMargin

      MouseArea { anchors.fill: parent; onClicked: {} }

      Item {
        id: keyCatcher
        anchors.fill: parent
        focus: true

        Keys.priority: Keys.BeforeItem
        Keys.onPressed: function(event) {
          if (event.key === Qt.Key_Escape) {
            if (root.filterText) root.setFilter("")
            else root.dismiss()
            event.accepted = true
          } else if (event.key === Qt.Key_Tab) {
            root.cycleCategory(1)
            event.accepted = true
          } else if (event.key === Qt.Key_Backtab) {
            root.cycleCategory(-1)
            event.accepted = true
          } else if (Util.editsFilter(event, root.filterText)) {
            root.setFilter(Util.editedFilter(event, root.filterText))
            event.accepted = true
          } else if (Util.readingKey(event) === Qt.Key_Left) {
            root.select(-1)
            event.accepted = true
          } else if (Util.readingKey(event) === Qt.Key_Right) {
            root.select(1)
            event.accepted = true
          } else if (event.key === Qt.Key_Up) {
            root.selectRow(-1)
            event.accepted = true
          } else if (event.key === Qt.Key_Down) {
            root.selectRow(1)
            event.accepted = true
          } else if (event.key === Qt.Key_PageUp) {
            root.selectPage(-1)
            event.accepted = true
          } else if (event.key === Qt.Key_PageDown) {
            root.selectPage(1)
            event.accepted = true
          } else if (event.key === Qt.Key_Home) {
            if (root.filteredEmojis.length > 0) {
              root.cursorActive = true
              root.selectedIndex = 0
              resultGrid.positionViewAtIndex(0, GridView.Contain)
            }
            event.accepted = true
          } else if (event.key === Qt.Key_End) {
            if (root.filteredEmojis.length > 0) {
              root.cursorActive = true
              root.selectedIndex = root.filteredEmojis.length - 1
              resultGrid.positionViewAtIndex(root.selectedIndex, GridView.Contain)
            }
            event.accepted = true
          } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
            var copyOnly = (event.modifiers & Qt.ControlModifier) !== 0
            if (root.cursorActive) root.activateIndex(root.selectedIndex, copyOnly)
            else if (root.filteredEmojis.length > 0) root.cursorActive = true
            event.accepted = true
          } else if (event.text && event.text.length === 1 && event.text.charCodeAt(0) >= 32 && event.text.charCodeAt(0) !== 127) {
            root.setFilter(root.filterText + event.text)
            event.accepted = true
          }
        }
      }

      Column {
        anchors.fill: parent
        anchors.topMargin: card.contentTopInset
        anchors.rightMargin: card.contentRightInset
        anchors.bottomMargin: card.contentBottomInset
        anchors.leftMargin: card.contentLeftInset
        spacing: root.contentSpacing

        // Search input header
        Rectangle {
          width: parent.width
          height: root.headerHeight
          radius: root.cornerRadius
          color: "transparent"

          Text {
            textFormat: Text.PlainText
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            text: root.filterText || strings.t("search.placeholder")
            color: root.foreground
            opacity: root.filterText ? 1 : 0.58
            font.family: root.fontFamily
            font.pixelSize: Style.font.heading
            elide: Text.ElideRight
          }
        }

        // Category tab strip
        Row {
          id: categoryBar
          width: parent.width
          height: root.categoryBarHeight
          spacing: Style.space(2)

          Repeater {
            model: root.categories
            delegate: Rectangle {
              required property var modelData
              readonly property bool active: root.activeCategory === modelData.id

              width: Math.max(Style.space(30), Math.floor((categoryBar.width - categoryBar.spacing * (root.categories.length - 1)) / root.categories.length))
              height: root.categoryBarHeight
              radius: root.cornerRadius
              color: active ? root.selectedBackground : "transparent"

              Text {
                textFormat: Text.PlainText
                anchors.centerIn: parent
                text: modelData.icon
                color: active ? root.selectedText : root.foreground
                opacity: active ? 1.0 : 0.72
                font.family: root.fontFamily
                font.pixelSize: Style.font.subtitle
              }

              MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: root.setCategory(modelData.id)
              }
            }
          }
        }

        // Emoji grid area
        Item {
          width: parent.width
          height: parent.height - root.headerHeight - root.categoryBarHeight - root.footerHeight - root.contentSpacing * 3

          GridView {
            id: resultGrid
            objectName: "emojiGrid"
            anchors.fill: parent
            model: root.filteredEmojis
            clip: true
            cellWidth: root.cellWidth
            cellHeight: root.cellHeight
            boundsBehavior: Flickable.StopAtBounds

            WheelHandler {
              acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
              target: null
              onWheel: function(event) {
                var delta = event.pixelDelta.y * Style.touchpadScrollFactor || event.angleDelta.y / 120 * root.cellHeight * 3
                if (delta === 0) return
                pointerGate.reset()
                var bottom = resultGrid.originY + Math.max(0, resultGrid.contentHeight - resultGrid.height)
                resultGrid.contentY = Math.max(resultGrid.originY, Math.min(bottom, resultGrid.contentY - delta))
                event.accepted = true
              }
            }

            delegate: Rectangle {
              required property int index
              required property var modelData

              readonly property bool hasCursor: root.cursorActive && index === root.selectedIndex

              width: root.cellWidth
              height: root.cellHeight
              radius: root.cornerRadius
              color: hasCursor ? root.selectedBackground : "transparent"

              Text {
                textFormat: Text.PlainText
                text: parent.modelData.e
                font.family: root.fontFamily
                font.pixelSize: Style.font.display
                anchors.centerIn: parent
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
              }

              MouseArea {
                id: mouseArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onPositionChanged: function(mouse) {
                  if (!pointerGate.moved(mouseArea, mouse)) return
                  root.cursorActive = true
                  root.selectedIndex = index
                }
                onClicked: function(mouse) {
                  root.cursorActive = true
                  root.selectedIndex = index
                  var copyOnly = (mouse.modifiers & Qt.ControlModifier) !== 0
                  root.activateIndex(index, copyOnly)
                }
              }
            }
          }

          // Empty / error / loading state
          Column {
            anchors.centerIn: parent
            width: parent.width - 2 * root.contentMargin
            spacing: Style.space(8)
            visible: (!root.engineReady && root.engineError !== "") || (root.engineReady && root.filteredEmojis.length === 0)

            Text {
              textFormat: Text.PlainText
              text: root.engineError ? "⚠️" : "󰈉"
              color: root.selectedText
              opacity: 0.8
              font.family: root.fontFamily
              font.pixelSize: Style.font.displayLarge
              horizontalAlignment: Text.AlignHCenter
              width: parent.width
            }

            Text {
              textFormat: Text.PlainText
              text: root.engineError ? root.engineError : strings.t("search.noMatches").arg(root.filterText)
              color: root.foreground
              opacity: 0.72
              font.family: root.fontFamily
              font.pixelSize: Style.font.body
              horizontalAlignment: Text.AlignHCenter
              wrapMode: Text.Wrap
              width: parent.width
            }
          }
        }

        // Footer: selected emoji name/keywords + action hint
        Item {
          width: parent.width
          height: root.footerHeight

          Text {
            textFormat: Text.PlainText
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            color: root.foreground
            opacity: 0.65
            font.family: root.fontFamily
            font.pixelSize: Style.font.caption
            elide: Text.ElideRight
            text: {
              if (root.cursorActive && root.selectedIndex >= 0 && root.selectedIndex < root.filteredEmojis.length) {
                var item = root.filteredEmojis[root.selectedIndex]
                return item.e + "  " + item.k
              }
              return strings.t("hint.actions")
            }
          }
        }
      }
    }
  }
}
