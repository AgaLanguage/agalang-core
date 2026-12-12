use cranelift_codegen::settings;
use cranelift_object::ObjectModule;

use crate::{analizer::Node, Arguments};

pub struct Compiler(Arguments);

impl Compiler {
  fn builder(&self) -> Result<cranelift_object::ObjectBuilder, cranelift_module::ModuleError> {
    let target = match self.0.flags.get(&crate::FlagName::Target) {
      Some(crate::FlagValue::String(s)) => s.clone(),
      _ => {
        #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
        {"x86_64-pc-windows-msvc".to_string()}
        #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
        {"x86_64-unknown-linux-gnu".to_string()}
      }
    };
    let triple = target.parse().unwrap();
    let isa_builder = cranelift_codegen::isa::lookup(triple).unwrap();

    let flags = settings::Flags::new(settings::builder());

    let isa = isa_builder.finish(flags).unwrap();
    cranelift_object::ObjectBuilder::new(isa, "program", cranelift_module::default_libcall_names())
  }
  pub fn compile(&self, ast: Node) {
    let builder = self.builder().unwrap();
    let module = ObjectModule::new(builder);
    module.finish();
  }
}
