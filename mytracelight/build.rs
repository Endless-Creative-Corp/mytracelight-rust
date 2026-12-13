//! Build script for `mytracelight`.

fn main() {
    // Define cfg aliases for better readability, and to reduce repetition.
    cfg_aliases::cfg_aliases! {
        mytracelight_embedded_svc_http: { all(target_os = "espidf", feature = "embedded-svc-http") },
        mytracelight_any_http_transport: { any(
            feature = "reqwest",
            feature = "curl",
            feature = "ureq",
            mytracelight_embedded_svc_http
        )},
    }
}
