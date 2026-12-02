(function () {
    const form = document.getElementById('address-form');
    if (!form) return;

    const country = document.getElementById('country');
    const state = document.getElementById('state');
    const city = document.getElementById('city');
    const province = document.getElementById('province');
    const district = document.getElementById('district');
    const worldFields = document.getElementById('world-fields');
    const turkiyeFields = document.getElementById('turkiye-fields');
    const old = form.dataset;

    function fill(select, items, placeholder, selected) {
        select.replaceChildren(new Option(placeholder, ''));
        for (const item of items) {
            const option = new Option(item.label, item.value);
            option.selected = String(item.value) === String(selected);
            select.add(option);
        }
    }

    async function load(url) {
        const response = await fetch(url, { headers: { Accept: 'application/json' } });
        return response.ok ? response.json() : [];
    }

    async function loadStates(selected) {
        const states = await load(`/world/countries/${country.value}/states`);
        fill(state, states.map((s) => ({ value: s.code, label: s.name })), 'Choose a state', selected);
    }

    async function loadCities(selected) {
        if (!state.value) {
            fill(city, [], 'Choose a state first');
            return;
        }
        const cities = await load(`/world/countries/${country.value}/states/${state.value}/cities`);
        fill(city, cities.map((c) => ({ value: c.name, label: c.name })), 'Choose a city', selected);
    }

    async function loadProvinces(selected) {
        const provinces = await load('/address/provinces');
        fill(province, provinces.map((p) => ({ value: p.id, label: `${String(p.id).padStart(2, '0')} ${p.name}` })), 'Choose an il', selected);
    }

    async function loadDistricts(selected) {
        if (!province.value) {
            fill(district, [], 'Choose an il first');
            return;
        }
        const districts = await load(`/address/provinces/${province.value}/districts`);
        fill(district, districts.map((d) => ({ value: d.name, label: d.name })), 'Choose an ilçe', selected);
    }

    async function switchCountry(initial) {
        const isTurkiye = country.value === 'TR';
        worldFields.hidden = isTurkiye;
        turkiyeFields.hidden = !isTurkiye;
        state.disabled = city.disabled = isTurkiye;
        province.disabled = district.disabled = !isTurkiye;

        if (isTurkiye) {
            await loadProvinces(initial ? old.oldProvince : '');
            await loadDistricts(initial ? old.oldDistrict : '');
        } else {
            await loadStates(initial ? old.oldState : '');
            await loadCities(initial ? old.oldCity : '');
        }
    }

    country.addEventListener('change', () => switchCountry(false));
    state.addEventListener('change', () => loadCities(''));
    province.addEventListener('change', () => loadDistricts(''));
    switchCountry(true);
})();
