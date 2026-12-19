// The toolbar icon opens the panel: Chrome's side panel, or Firefox's sidebar.
if (chrome.sidePanel) {
  chrome.sidePanel.setPanelBehavior({ openPanelOnActionClick: true }).catch(console.error);
} else {
  chrome.action.onClicked.addListener(() => chrome.sidebarAction.toggle());
}
