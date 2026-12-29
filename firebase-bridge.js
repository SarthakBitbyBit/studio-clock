// Thin dynamic ES module bridge exposing Firebase v11 Auth + offline Firestore
// persistence to the Rust/WASM Yew application via window.__studioFirebase.
// All Firebase SDK imports are loaded dynamically inside try/catch so offline cold boots
// before CDN caching never crash WASM initialization.

const FIREBASE_VERSION = "11.2.0";
const FIREBASE_BASE = `https://www.gstatic.com/firebasejs/${FIREBASE_VERSION}`;

function hasValue(val) {
  return typeof val === "string" && val.trim().length > 0 && !val.startsWith("your-");
}

function getConfig() {
  const cfg = window.__STUDIO_FIREBASE_CONFIG__;
  if (!cfg || typeof cfg !== "object") return null;
  if (
    hasValue(cfg.apiKey) &&
    hasValue(cfg.authDomain) &&
    hasValue(cfg.projectId) &&
    hasValue(cfg.appId)
  ) {
    return cfg;
  }
  return null;
}

const state = {
  configured: Boolean(getConfig()),
  initialized: false,
  initPromise: null,
  app: null,
  auth: null,
  db: null,
  authMod: null,
  fsMod: null,
  provider: null,
  unsubs: [],
  authUnsub: null,
  callbacks: null,
  pending: {},
};

function emitPending() {
  if (!state.callbacks || !state.callbacks.onPending) return;
  const anyPending = Object.values(state.pending).some(Boolean);
  state.callbacks.onPending(anyPending);
}

function clearSubscriptions() {
  for (const unsub of state.unsubs) {
    try {
      unsub();
    } catch (_) {
      // ignore
    }
  }
  state.unsubs = [];
  state.pending = {};
  emitPending();
}

async function ensureInit() {
  const cfg = getConfig();
  if (!cfg) {
    state.configured = false;
    return false;
  }
  state.configured = true;
  if (state.initialized) return true;
  if (state.initPromise) return state.initPromise;

  state.initPromise = (async () => {
    try {
      const [appMod, authMod, fsMod] = await Promise.all([
        import(`${FIREBASE_BASE}/firebase-app.js`),
        import(`${FIREBASE_BASE}/firebase-auth.js`),
        import(`${FIREBASE_BASE}/firebase-firestore.js`),
      ]);

      const app = appMod.initializeApp(cfg);
      const auth = authMod.getAuth(app);
      try {
        await authMod.setPersistence(auth, authMod.browserLocalPersistence);
      } catch (err) {
        console.warn("Could not enable browserLocalPersistence:", err);
      }

      const db = fsMod.initializeFirestore(app, {
        localCache: fsMod.persistentLocalCache({
          tabManager: fsMod.persistentMultipleTabManager(),
        }),
      });

      const provider = new authMod.GoogleAuthProvider();
      provider.setCustomParameters({ prompt: "select_account" });

      state.app = app;
      state.auth = auth;
      state.db = db;
      state.authMod = authMod;
      state.fsMod = fsMod;
      state.provider = provider;
      state.initialized = true;
      return true;
    } catch (err) {
      console.warn("Firebase SDK failed to initialize (continuing offline):", err);
      state.initPromise = null;
      return false;
    }
  })();

  return state.initPromise;
}

function subscribeUser(uid) {
  clearSubscriptions();
  const { db, fsMod, callbacks } = state;
  if (!db || !fsMod || !callbacks) return;

  const mark = (key, hasPending) => {
    state.pending[key] = Boolean(hasPending);
    emitPending();
  };

  const watchCollection = (key, colName, handler) => {
    if (!handler) return;
    const ref = fsMod.collection(db, "users", uid, colName);
    const unsub = fsMod.onSnapshot(
      ref,
      { includeMetadataChanges: true },
      (snap) => {
        mark(key, snap.metadata.hasPendingWrites);
        const items = [];
        snap.forEach((d) => items.push(d.data()));
        handler(JSON.stringify(items));
      },
      (err) => console.warn(`Firestore ${colName} error:`, err),
    );
    state.unsubs.push(unsub);
  };

  const watchSingleton = (key, colName, docId, handler) => {
    if (!handler) return;
    const ref = fsMod.doc(db, "users", uid, colName, docId);
    const unsub = fsMod.onSnapshot(
      ref,
      { includeMetadataChanges: true },
      (snap) => {
        mark(key, snap.metadata.hasPendingWrites);
        handler(snap.exists() ? JSON.stringify(snap.data()) : "null");
      },
      (err) => console.warn(`Firestore ${colName}/${docId} error:`, err),
    );
    state.unsubs.push(unsub);
  };

  watchCollection("shifts", "shifts", (json) => callbacks.onShifts(json));
  watchCollection("weeklyLocks", "weeklyLocks", (json) => callbacks.onWeeklyLocks(json));
  watchCollection("reviews", "reviews", (json) => callbacks.onReviews(json));
  watchCollection("customMetrics", "customMetrics", (json) => callbacks.onCustomMetrics(json));
  watchCollection("roadmapProgress", "roadmapProgress", (json) => callbacks.onRoadmapProgress(json));
  watchCollection("dailyCheckIns", "dailyCheckIns", (json) => callbacks.onDailyCheckIns(json));
  watchCollection("structuredReviews", "structuredReviews", (json) => callbacks.onStructuredReviews(json));
  watchCollection("networkContacts", "networkContacts", (json) => callbacks.onNetworkContacts(json));
  watchCollection("financeEntries", "financeEntries", (json) => callbacks.onFinanceEntries(json));
  watchCollection("opportunityRecords", "opportunityRecords", (json) => callbacks.onOpportunityRecords(json));

  watchSingleton("careerResources", "careerState", "resources", (json) => callbacks.onCareerResources(json));
  watchSingleton("roadmapPack", "careerState", "roadmapPack", (json) => callbacks.onRoadmapPack(json));
  watchSingleton("activeShift", "activeShift", "current", (json) => callbacks.onActiveShift(json));
  watchSingleton("settings", "settings", "preferences", (json) => callbacks.onSettings(json));
}

window.__studioFirebase = {
  isConfigured() {
    return Boolean(getConfig());
  },

  async connect(callbacks) {
    state.callbacks = callbacks;
    const ok = await ensureInit();
    if (!ok) {
      callbacks.onAuth(JSON.stringify({ ready: true, user: null, sdkFailed: true }));
      return false;
    }

    const { auth, authMod } = state;
    try {
      await authMod.getRedirectResult(auth);
    } catch (err) {
      console.warn("Redirect sign-in result error:", err);
    }

    if (state.authUnsub) {
      state.authUnsub();
      state.authUnsub = null;
    }

    state.authUnsub = authMod.onAuthStateChanged(auth, (user) => {
      if (user) {
        callbacks.onAuth(
          JSON.stringify({
            ready: true,
            user: {
              uid: user.uid,
              displayName: user.displayName || "",
              email: user.email || "",
            },
            sdkFailed: false,
          }),
        );
        subscribeUser(user.uid);
      } else {
        clearSubscriptions();
        callbacks.onAuth(JSON.stringify({ ready: true, user: null, sdkFailed: false }));
      }
    });

    return true;
  },

  disconnect() {
    clearSubscriptions();
    if (state.authUnsub) {
      state.authUnsub();
      state.authUnsub = null;
    }
    state.callbacks = null;
  },

  async signIn() {
    const ok = await ensureInit();
    if (!ok) {
      throw new Error("Firebase is not available. Check your config or network connection.");
    }
    const { auth, authMod, provider } = state;
    await authMod.setPersistence(auth, authMod.browserLocalPersistence);
    try {
      await authMod.signInWithPopup(auth, provider);
    } catch (err) {
      const code = err && typeof err === "object" && "code" in err ? String(err.code) : "";
      if (
        code === "auth/popup-blocked" ||
        code === "auth/operation-not-supported-in-this-environment"
      ) {
        await authMod.signInWithRedirect(auth, provider);
        return;
      }
      throw err;
    }
  },

  async signOut() {
    if (!state.initialized || !state.auth || !state.authMod) return;
    clearSubscriptions();
    await state.authMod.signOut(state.auth);
  },

  async setDoc(pathJson, dataJson) {
    if (!state.initialized || !state.db || !state.fsMod) return;
    const segments = JSON.parse(pathJson);
    const data = JSON.parse(dataJson);
    const ref = state.fsMod.doc(state.db, ...segments);
    await state.fsMod.setDoc(ref, data);
  },

  async deleteDoc(pathJson) {
    if (!state.initialized || !state.db || !state.fsMod) return;
    const segments = JSON.parse(pathJson);
    const ref = state.fsMod.doc(state.db, ...segments);
    await state.fsMod.deleteDoc(ref);
  },

  async applyBatch(opsJson) {
    if (!state.initialized || !state.db || !state.fsMod) return;
    const ops = JSON.parse(opsJson);
    const chunkSize = 400;
    for (let i = 0; i < ops.length; i += chunkSize) {
      const batch = state.fsMod.writeBatch(state.db);
      for (const op of ops.slice(i, i + chunkSize)) {
        const ref = state.fsMod.doc(state.db, ...op.path);
        if (op.op === "delete") {
          batch.delete(ref);
        } else {
          batch.set(ref, op.data);
        }
      }
      await batch.commit();
    }
  },
};
