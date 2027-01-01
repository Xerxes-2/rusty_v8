// patches/v8-memory-global.patch. In a process of its own because of its flags.

use std::pin::pin;

const SOURCE: &str = "
  function survives(name, prefix, optimize, isOptimized) {
    const read = new Function(`return ${prefix}${name}.n`);
    const write = (n) => {
      delete globalThis[name];
      globalThis[name] = { n };
    };
    write(1);
    %PrepareFunctionForOptimization(read);
    read();
    read();
    optimize(read);
    read();
    if (!isOptimized(read)) throw new Error('not optimized');
    write(2);
    const before = isOptimized(read);
    if (read() !== 2) throw new Error('a stale value');
    return before && isOptimized(read);
  }
  const maglev = [(f) => %OptimizeMaglevOnNextCall(f), (f) => %ActiveTierIsMaglev(f)];
  const turbofan = [(f) => %OptimizeFunctionOnNextCall(f), (f) => %ActiveTierIsTurbofan(f)];
  ['Memory', 'Other'].map((name) => ['', 'globalThis.'].map((prefix) =>
    [maglev, turbofan].map((tier) => survives(name, prefix, ...tier)))).join()";

#[test]
fn code_that_reads_memory_survives_its_replacement() {
  v8::V8::set_flags_from_string("--allow-natives-syntax --maglev");
  v8::V8::initialize_platform(v8::new_default_platform(0, false).make_shared());
  v8::V8::initialize();
  let isolate = &mut v8::Isolate::new(Default::default());
  let scope = pin!(v8::HandleScope::new(isolate));
  let scope = &mut scope.init();
  let context = v8::Context::new(scope, Default::default());
  let scope = &mut v8::ContextScope::new(scope, context);
  let source = v8::String::new(scope, SOURCE).unwrap();
  let script = v8::Script::compile(scope, source, None).unwrap();
  let result = script.run(scope).expect("the script throws");
  // `Other` shows that the test notices a deoptimization.
  assert_eq!(
    result.to_rust_string_lossy(scope),
    "true,true,true,true,false,false,false,false"
  );
}
