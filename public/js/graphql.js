// Sends the GraphQL query of the demo page to the endpoint and shows the JSON answer.
(function () {
    var form = document.getElementById("graphql-form");
    var query = document.getElementById("query");
    var result = document.getElementById("graphql-result");
    var example = document.getElementById("example");

    if (!form) {
        return;
    }

    example.addEventListener("change", function () {
        var template = document.querySelector('template[data-example="' + example.value + '"]');
        if (template) {
            query.value = template.content.textContent;
        }
    });

    form.addEventListener("submit", function (event) {
        event.preventDefault();
        result.textContent = "Running...";

        fetch(form.dataset.endpoint, {
            method: "POST",
            headers: { "content-type": "application/json", "accept": "application/json" },
            body: JSON.stringify({ query: query.value })
        })
            .then(function (response) { return response.json(); })
            .then(function (json) { result.textContent = JSON.stringify(json, null, 2); })
            .catch(function (error) { result.textContent = "Request failed: " + error; });
    });
})();
