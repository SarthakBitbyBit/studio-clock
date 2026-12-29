use js_sys::{Function, Object, Promise, Reflect};
use serde::Serialize;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

fn get_bridge() -> Option<JsValue> {
    let window = web_sys::window()?;
    let bridge = Reflect::get(&window, &JsValue::from_str("__studioFirebase")).ok()?;
    if bridge.is_undefined() || bridge.is_null() {
        None
    } else {
        Some(bridge)
    }
}

fn call_method0(bridge: &JsValue, name: &str) -> Result<JsValue, String> {
    let prop = Reflect::get(bridge, &JsValue::from_str(name))
        .map_err(|e| format_js_error(&e))?;
    let func: Function = prop
        .dyn_into()
        .map_err(|_| format!("Bridge method '{name}' missing"))?;
    func.call0(bridge).map_err(|e| format_js_error(&e))
}

fn call_method1(bridge: &JsValue, name: &str, arg1: &JsValue) -> Result<JsValue, String> {
    let prop = Reflect::get(bridge, &JsValue::from_str(name))
        .map_err(|e| format_js_error(&e))?;
    let func: Function = prop
        .dyn_into()
        .map_err(|_| format!("Bridge method '{name}' missing"))?;
    func.call1(bridge, arg1).map_err(|e| format_js_error(&e))
}

fn call_method2(
    bridge: &JsValue,
    name: &str,
    arg1: &JsValue,
    arg2: &JsValue,
) -> Result<JsValue, String> {
    let prop = Reflect::get(bridge, &JsValue::from_str(name))
        .map_err(|e| format_js_error(&e))?;
    let func: Function = prop
        .dyn_into()
        .map_err(|_| format!("Bridge method '{name}' missing"))?;
    func.call2(bridge, arg1, arg2).map_err(|e| format_js_error(&e))
}

fn format_js_error(err: &JsValue) -> String {
    if let Ok(msg) = Reflect::get(err, &JsValue::from_str("message")) {
        if let Some(s) = msg.as_string() {
            return s;
        }
    }
    err.as_string()
        .unwrap_or_else(|| "Firebase operation failed.".to_string())
}

pub fn is_configured() -> bool {
    let Some(bridge) = get_bridge() else {
        return false;
    };
    call_method0(&bridge, "isConfigured")
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

pub fn is_online() -> bool {
    web_sys::window()
        .map(|w| w.navigator().on_line())
        .unwrap_or(true)
}

/// Keeps JS closures alive for the duration of the Firebase connection.
pub struct FirebaseSession {
    _closures: Vec<Closure<dyn FnMut(String)>>,
    _pending_closure: Closure<dyn FnMut(bool)>,
}

impl Drop for FirebaseSession {
    fn drop(&mut self) {
        if let Some(bridge) = get_bridge() {
            let _ = call_method0(&bridge, "disconnect");
        }
    }
}

pub struct FirebaseCallbacks {
    pub on_auth: Box<dyn FnMut(String)>,
    pub on_shifts: Box<dyn FnMut(String)>,
    pub on_weekly_locks: Box<dyn FnMut(String)>,
    pub on_reviews: Box<dyn FnMut(String)>,
    pub on_custom_metrics: Box<dyn FnMut(String)>,
    pub on_roadmap_progress: Box<dyn FnMut(String)>,
    pub on_daily_check_ins: Box<dyn FnMut(String)>,
    pub on_structured_reviews: Box<dyn FnMut(String)>,
    pub on_network_contacts: Box<dyn FnMut(String)>,
    pub on_finance_entries: Box<dyn FnMut(String)>,
    pub on_opportunity_records: Box<dyn FnMut(String)>,
    pub on_career_resources: Box<dyn FnMut(String)>,
    pub on_roadmap_pack: Box<dyn FnMut(String)>,
    pub on_active_shift: Box<dyn FnMut(String)>,
    pub on_settings: Box<dyn FnMut(String)>,
    pub on_pending: Box<dyn FnMut(bool)>,
}

pub fn connect(cbs: FirebaseCallbacks) -> Result<FirebaseSession, String> {
    let bridge = get_bridge().ok_or_else(|| "Firebase bridge not loaded.".to_string())?;
    let obj = Object::new();

    let c_auth = Closure::wrap(cbs.on_auth);
    let c_shifts = Closure::wrap(cbs.on_shifts);
    let c_locks = Closure::wrap(cbs.on_weekly_locks);
    let c_reviews = Closure::wrap(cbs.on_reviews);
    let c_metrics = Closure::wrap(cbs.on_custom_metrics);
    let c_roadmap_progress = Closure::wrap(cbs.on_roadmap_progress);
    let c_daily_check_ins = Closure::wrap(cbs.on_daily_check_ins);
    let c_structured_reviews = Closure::wrap(cbs.on_structured_reviews);
    let c_network_contacts = Closure::wrap(cbs.on_network_contacts);
    let c_finance_entries = Closure::wrap(cbs.on_finance_entries);
    let c_opportunity_records = Closure::wrap(cbs.on_opportunity_records);
    let c_career_resources = Closure::wrap(cbs.on_career_resources);
    let c_roadmap_pack = Closure::wrap(cbs.on_roadmap_pack);
    let c_active = Closure::wrap(cbs.on_active_shift);
    let c_settings = Closure::wrap(cbs.on_settings);
    let c_pending = Closure::wrap(cbs.on_pending);

    let pairs: [(&str, &JsValue); 16] = [
        ("onAuth", c_auth.as_ref()),
        ("onShifts", c_shifts.as_ref()),
        ("onWeeklyLocks", c_locks.as_ref()),
        ("onReviews", c_reviews.as_ref()),
        ("onCustomMetrics", c_metrics.as_ref()),
        ("onRoadmapProgress", c_roadmap_progress.as_ref()),
        ("onDailyCheckIns", c_daily_check_ins.as_ref()),
        ("onStructuredReviews", c_structured_reviews.as_ref()),
        ("onNetworkContacts", c_network_contacts.as_ref()),
        ("onFinanceEntries", c_finance_entries.as_ref()),
        ("onOpportunityRecords", c_opportunity_records.as_ref()),
        ("onCareerResources", c_career_resources.as_ref()),
        ("onRoadmapPack", c_roadmap_pack.as_ref()),
        ("onActiveShift", c_active.as_ref()),
        ("onSettings", c_settings.as_ref()),
        ("onPending", c_pending.as_ref()),
    ];
    for (key, val) in pairs {
        let _ = Reflect::set(&obj, &JsValue::from_str(key), val);
    }

    let _ = call_method1(&bridge, "connect", &obj.into())?;

    Ok(FirebaseSession {
        _closures: vec![
            c_auth,
            c_shifts,
            c_locks,
            c_reviews,
            c_metrics,
            c_roadmap_progress,
            c_daily_check_ins,
            c_structured_reviews,
            c_network_contacts,
            c_finance_entries,
            c_opportunity_records,
            c_career_resources,
            c_roadmap_pack,
            c_active,
            c_settings,
        ],
        _pending_closure: c_pending,
    })
}

pub async fn sign_in() -> Result<(), String> {
    let bridge = get_bridge().ok_or_else(|| "Firebase bridge not loaded.".to_string())?;
    let val = call_method0(&bridge, "signIn")?;
    let promise: Promise = val
        .dyn_into()
        .map_err(|_| "Invalid signIn promise".to_string())?;
    JsFuture::from(promise)
        .await
        .map(|_| ())
        .map_err(|e| format_js_error(&e))
}

pub async fn sign_out() -> Result<(), String> {
    let Some(bridge) = get_bridge() else {
        return Ok(());
    };
    let val = call_method0(&bridge, "signOut")?;
    let promise: Promise = val
        .dyn_into()
        .map_err(|_| "Invalid signOut promise".to_string())?;
    JsFuture::from(promise)
        .await
        .map(|_| ())
        .map_err(|e| format_js_error(&e))
}

pub async fn set_doc<T: Serialize>(path: &[&str], data: &T) -> Result<(), String> {
    let Some(bridge) = get_bridge() else {
        return Ok(());
    };
    let path_json = serde_json::to_string(path).map_err(|e| e.to_string())?;
    let data_json = serde_json::to_string(data).map_err(|e| e.to_string())?;
    let val = call_method2(
        &bridge,
        "setDoc",
        &JsValue::from_str(&path_json),
        &JsValue::from_str(&data_json),
    )?;
    let promise: Promise = val
        .dyn_into()
        .map_err(|_| "Invalid setDoc promise".to_string())?;
    JsFuture::from(promise)
        .await
        .map(|_| ())
        .map_err(|e| format_js_error(&e))
}

pub async fn delete_doc(path: &[&str]) -> Result<(), String> {
    let Some(bridge) = get_bridge() else {
        return Ok(());
    };
    let path_json = serde_json::to_string(path).map_err(|e| e.to_string())?;
    let val = call_method1(&bridge, "deleteDoc", &JsValue::from_str(&path_json))?;
    let promise: Promise = val
        .dyn_into()
        .map_err(|_| "Invalid deleteDoc promise".to_string())?;
    JsFuture::from(promise)
        .await
        .map(|_| ())
        .map_err(|e| format_js_error(&e))
}

#[derive(Serialize)]
pub struct BatchOp {
    pub op: &'static str,
    pub path: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl BatchOp {
    pub fn set<T: Serialize>(path: &[&str], value: &T) -> Result<Self, String> {
        Ok(Self {
            op: "set",
            path: path.iter().map(|s| s.to_string()).collect(),
            data: Some(serde_json::to_value(value).map_err(|e| e.to_string())?),
        })
    }

    pub fn delete(path: &[&str]) -> Self {
        Self {
            op: "delete",
            path: path.iter().map(|s| s.to_string()).collect(),
            data: None,
        }
    }
}

pub async fn apply_batch(ops: &[BatchOp]) -> Result<(), String> {
    if ops.is_empty() {
        return Ok(());
    }
    let Some(bridge) = get_bridge() else {
        return Ok(());
    };
    let ops_json = serde_json::to_string(ops).map_err(|e| e.to_string())?;
    let val = call_method1(&bridge, "applyBatch", &JsValue::from_str(&ops_json))?;
    let promise: Promise = val
        .dyn_into()
        .map_err(|_| "Invalid applyBatch promise".to_string())?;
    JsFuture::from(promise)
        .await
        .map(|_| ())
        .map_err(|e| format_js_error(&e))
}
