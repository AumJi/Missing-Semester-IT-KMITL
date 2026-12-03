import { appErrorMessage, getAppStatus, type AppStatus } from "./services/app-status";
import "./styles/app.css";
import "./styles/m2.css";
import { setupM2 } from "./m2-ui";

function requireElement(id: string): HTMLElement {
  const element = document.getElementById(id);
  if (!element) {
    throw new Error(`Missing application element: ${id}`);
  }
  return element;
}

const mainContent = requireElement("main-content");
const screens = [...document.querySelectorAll<HTMLElement>("[data-screen]")];
const routeLinks = document.querySelectorAll<HTMLAnchorElement>("[data-route]");
const sessionStatus = requireElement("session-status");
const sessionDescription = requireElement("session-description");
const connectionStatus = requireElement("backend-status");
const appVersion = requireElement("app-version");
const autoCapture = requireElement("auto-capture");
const connectionError = requireElement("connection-error");
const connectionMessage = requireElement("connection-message");

const sessionLabels: Record<AppStatus["session_state"], string> = {
  idle: "No active session",
};

function showRoute(moveFocus: boolean): void {
  const requestedRoute = window.location.hash.slice(1);
  const route = screens.some((screen) => screen.dataset.screen === requestedRoute)
    ? requestedRoute
    : "dashboard";

  for (const screen of screens) {
    screen.hidden = screen.dataset.screen !== route;
    if (!screen.hidden && moveFocus) {
      screen.querySelector("h1")?.focus();
    }
  }

  for (const link of routeLinks) {
    if (link.dataset.route === route) {
      link.setAttribute("aria-current", "page");
    } else {
      link.removeAttribute("aria-current");
    }
  }
}

async function refreshStatus(): Promise<void> {
  connectionError.hidden = true;
  sessionStatus.textContent = "Connecting…";
  sessionDescription.textContent = "Waiting for the local monitoring backend.";
  connectionStatus.textContent = "Connecting…";
  appVersion.textContent = "Pending";
  autoCapture.textContent = "Pending";

  try {
    const status = await getAppStatus();
    sessionStatus.textContent = sessionLabels[status.session_state];
    sessionDescription.textContent = "Select a running process below. Monitoring begins in M3.";
    connectionStatus.textContent = "Connected";
    appVersion.textContent = status.app_version;
    autoCapture.textContent = status.auto_capture_enabled ? "On" : "Off";
  } catch (error) {
    sessionStatus.textContent = "Status unavailable";
    sessionDescription.textContent = "The session status could not be loaded.";
    connectionStatus.textContent = "Unavailable";
    appVersion.textContent = "Unavailable";
    autoCapture.textContent = "Unavailable";
    connectionMessage.textContent = appErrorMessage(error);
    connectionError.hidden = false;
  }
}

requireElement("skip-link").addEventListener("click", (event) => {
  event.preventDefault();
  mainContent.focus();
});
requireElement("retry-connection").addEventListener("click", () => void refreshStatus());
window.addEventListener("hashchange", () => showRoute(true));
showRoute(false);
void refreshStatus();
setupM2();
