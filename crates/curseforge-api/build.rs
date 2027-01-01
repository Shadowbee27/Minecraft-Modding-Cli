// const OPENAPI_V2_JSON: &str = "https://api.modrinth.com/openapi/v2.json";
fn main() {
  let src = "openapi.yml";

  println!("cargo:rerun-if-changed={}", src);
  let file = std::fs::File::open(src).unwrap();
  let spec = serde_yaml_ng::from_reader(file)
    .unwrap_or_else(|e| panic!("OpenAPI deserialization failed:\n{e:#?}"));
  let mut settings = progenitor::GenerationSettings::default();
  settings.with_interface(progenitor::InterfaceStyle::Builder);
  let generator = progenitor::Generator::build(&settings, &spec).unwrap();
  let tokens = generator.generate_sdk().into_stream();
  let ast = syn::parse2(tokens).unwrap();
  let content = prettyplease::unparse(&ast);

  let mut out_file = std::path::Path::new("src").to_path_buf();
  out_file.push("lib.rs");

  std::fs::write(out_file, content).unwrap();
}
