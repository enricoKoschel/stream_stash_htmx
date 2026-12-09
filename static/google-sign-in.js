let googleLoginState = "";

async function initGoogleSignIn() {
    const clientId = document.querySelector('meta[name="google-client-id"]').content;
    const nonceRes = await fetch("/login/nonce", { method: "POST" });
    if (!nonceRes.ok) {
        console.error("Failed to fetch login nonce:", nonceRes.status);
        return;
    }

    const { nonce, state } = await nonceRes.json();
    googleLoginState = state;

    google.accounts.id.initialize({
        client_id: clientId,
        ux_mode: "popup",
        auto_select: false,
        nonce,
        callback: onGoogleCredential,
    });
    renderGoogleButtons();
}

function renderGoogleButtons() {
    document.querySelectorAll(".g_id_signin").forEach((el) => {
        google.accounts.id.renderButton(el, {
            type: "standard",
            shape: "rectangular",
            theme: "outline_dark",
            size: "large",
            state: googleLoginState,
            text: "singin_with",
        });
    });
}

async function onGoogleCredential(response) {
    try {
        const res = await fetch("/login", {
            method: "POST",
            headers: { "Content-Type": "application/x-www-form-urlencoded" },
            body: new URLSearchParams({
                credential: response.credential,
                state: response.state ?? "",
            }),
        });
        if (res.ok) {
            window.location.assign("/");
            return;
        }
        console.error("Login failed:", res.status, await res.text());
    } catch (e) {
        console.error("Login failed:", e);
    }
    alert("Login failed. Please try again.");
    // The nonce is single-use, so request a fresh one
    initGoogleSignIn();
}

document.addEventListener("account-deleted", (event) => {
    const id = event.detail.googleAccountId;
    const reload = () => window.location.assign("/");
    if (!id || !window.google?.accounts?.id) {
        reload();
        return;
    }

    // Revoking fails if the browser has no usable Google session (e.g. blocked third-party
    // cookies), so the user is pointed to their Google account to remove the app manually
    let finished = false;
    const finish = (successful) => {
        if (finished) return;
        finished = true;
        if (successful) {
            reload();
        } else {
            document.getElementById("revoke-failed-modal").showModal();
        }
    };

    setTimeout(() => finish(false), 5000);
    google.accounts.id.revoke(id, (result) => {
        if (!result.successful) console.error("Google revoke failed:", result.error);
        finish(result.successful);
    });
});

window.onGoogleLibraryLoad = initGoogleSignIn;
document.addEventListener("htmx:afterSettle", () => {
    if (window.google?.accounts?.id) renderGoogleButtons();
});
