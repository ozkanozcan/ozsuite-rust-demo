// The service worker of the Web Push demo: shows each push message and opens its URL when the notification is clicked.
// It is served from the site root so that its scope covers the whole demo.
self.addEventListener("install", function () {
    self.skipWaiting();
});

self.addEventListener("activate", function (event) {
    event.waitUntil(self.clients.claim());
});

self.addEventListener("push", function (event) {
    var message = {};

    try {
        message = event.data ? event.data.json() : {};
    } catch (error) {
        message = { body: event.data ? event.data.text() : "" };
    }

    event.waitUntil(self.registration.showNotification(message.title || "Notification", message));
});

self.addEventListener("notificationclick", function (event) {
    event.notification.close();

    var url = event.notification.data && event.notification.data.url;

    if (url) {
        event.waitUntil(self.clients.openWindow(url));
    }
});
