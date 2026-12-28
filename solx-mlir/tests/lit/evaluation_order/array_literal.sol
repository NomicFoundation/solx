// RUN: slang --emit-mlir=sol %evaluation_order/array_literal.sol | FileCheck %s

// CHECK: sol.func @{{.*enumElement.*}}
// CHECK:   %[[FIRST:.*]] = sol.cleanup %{{.*}} : !sol.enum<1>
// CHECK:   sol.call @{{.*failChoice.*}}
// CHECK:   %[[SECOND:.*]] = sol.cleanup %{{.*}} : !sol.enum<1>
// CHECK:   sol.array_lit %[[FIRST]], %[[SECOND]] :
