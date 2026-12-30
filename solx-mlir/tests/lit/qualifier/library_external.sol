// RUN: slang --emit-mlir=sol %qualified_external_call/main.sol %qualified_external_call/library.sol | FileCheck %s

// CHECK: sol.func @{{.*externalCall.*}}
// CHECK:   sol.lib_addr
// CHECK:   sol.ext_call "{{.*half.*}}"({{.*}}library_call

// CHECK: sol.func @{{.*tried.*}}
// CHECK:   sol.lib_addr
// CHECK:   sol.ext_call "{{.*half.*}}"({{.*}}try_call
// CHECK:   sol.try
