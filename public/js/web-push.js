// Subscribes this browser to Web Push, posts the subscription to the demo, asks it for a test notification and
// removes the subscription again. The service worker is /webpush-sw.js, served from the site root.
(function () {
    var root = document.getElementById("web-push");

    if (!root) {
        return;
    }

    var subscribeButton = document.getElementById("web-push-subscribe");
    var testButton = document.getElementById("web-push-test");
    var unsubscribeButton = document.getElementById("web-push-unsubscribe");
    var status = document.getElementById("web-push-status");
    var count = document.getElementById("web-push-count");
    var publicKey = root.dataset.publicKey;
    var supported = "serviceWorker" in navigator && "PushManager" in window && "Notification" in window;

    function say(message, kind) {
        status.textContent = message;
        status.className = "alert alert-" + (kind || "ok");
    }

    function urlBase64ToUint8Array(base64) {
        var padded = (base64 + "=".repeat((4 - (base64.length % 4)) % 4)).replace(/-/g, "+").replace(/_/g, "/");

        return Uint8Array.from(atob(padded), function (character) { return character.charCodeAt(0); });
    }

    // The token is read for every request, as the framework's CSRF guide recommends.
    function post(url, body) {
        var headers = {
            "content-type": "application/json",
            "accept": "application/json",
            "x-csrf-token": document.querySelector('meta[name="csrf-token"]').content
        };

        return fetch(url, { method: "POST", headers: headers, body: body === undefined ? undefined : JSON.stringify(body) })
            .then(function (response) {
                return response.json().catch(function () { return {}; }).then(function (json) {
                    if (!response.ok) {
                        throw new Error(json.message || "The request failed (" + response.status + ").");
                    }

                    if (typeof json.subscriptions === "number") {
                        count.textContent = json.subscriptions;
                    }

                    return json;
                });
            });
    }

    function registration() {
        return navigator.serviceWorker.register("/webpush-sw.js", { scope: "/", updateViaCache: "none" })
            .then(function () { return navigator.serviceWorker.ready; });
    }

    function subscribe() {
        // The permission prompt needs the click's user activation, so it comes before anything is awaited.
        return Notification.requestPermission().then(function (permission) {
            if (permission !== "granted") {
                throw new Error("Notifications are blocked for this site. Allow them in the browser's site settings.");
            }

            return registration();
        }).then(function (worker) {
            return worker.pushManager.subscribe({
                userVisibleOnly: true,
                applicationServerKey: urlBase64ToUint8Array(publicKey)
            });
        }).then(function (subscription) {
            return post(root.dataset.subscribeUrl, subscription.toJSON());
        });
    }

    function unsubscribe() {
        return navigator.serviceWorker.getRegistration("/").then(function (worker) {
            return worker ? worker.pushManager.getSubscription() : null;
        }).then(function (subscription) {
            if (!subscription) {
                throw new Error("This browser has no push subscription.");
            }

            var endpoint = subscription.endpoint;

            return post(root.dataset.unsubscribeUrl, { endpoint: endpoint }).then(function (json) {
                return subscription.unsubscribe().then(function () { return json; });
            });
        });
    }

    function run(button, working, action) {
        button.disabled = true;
        say(working, "warn");

        action().then(function (json) {
            say(json.message, "ok");
        }).catch(function (error) {
            say(error.message, "error");
        }).then(function () {
            button.disabled = false;
        });
    }

    if (!supported) {
        say("This browser does not support Web Push (it needs service workers, the Push API and notifications).", "error");
        [subscribeButton, testButton, unsubscribeButton].forEach(function (button) { button.disabled = true; });

        return;
    }

    subscribeButton.addEventListener("click", function () { run(subscribeButton, "Subscribing...", subscribe); });
    testButton.addEventListener("click", function () {
        run(testButton, "Sending...", function () { return post(root.dataset.testUrl); });
    });
    unsubscribeButton.addEventListener("click", function () { run(unsubscribeButton, "Unsubscribing...", unsubscribe); });
})();
