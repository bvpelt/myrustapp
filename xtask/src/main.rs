use std::process::Command;

fn main() {
    generate(
        "openapi/authentication.yaml",
        "generated/authentication",
        "authentication",
        "1.0.0",
    );

    generate("openapi/login.yaml", "generated/login", "login", "1.0.0");

    generate(
        "openapi/timeseries.yaml",
        "generated/timeseries",
        "timeseries",
        "1.0.0",
    );
}

fn generate(spec: &str, out: &str, package: &str, version: &str) {
    println!("Genereren van {}", spec);

    let additional_properties = format!("packageName={},packageVersion={}", package, version);

    let status = Command::new("java")
        .args([
            "-jar",
            "openapi-generator-cli.jar",
            "generate",
            "-i",
            spec,
            "-g",
            "rust",
            "-o",
            out,
            "--additional-properties",
            &additional_properties,
        ])
        .status()
        .expect("Kon generator niet starten");

    if !status.success() {
        panic!("OpenAPI generatie gefaald voor {}", spec);
    }
}
