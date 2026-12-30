// RUN: slang --emit-mlir=sol %module_qualifier/main.sol %module_qualifier/module.sol %module_qualifier/nested.sol | FileCheck %s

// CHECK: sol.func @{{.*chain.*}}
// CHECK:   sol.constant 7

// CHECK: sol.func @{{.*chained.*}}
// CHECK:   sol.call @{{.*half.*}}

// CHECK: sol.func @{{.*plain.*}}
// CHECK:   sol.call @{{.*half.*}}

// CHECK: sol.func @{{.*starred.*}}
// CHECK:   sol.call @{{.*half.*}}
