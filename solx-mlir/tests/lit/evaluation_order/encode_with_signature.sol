// RUN: slang --emit-mlir=sol %evaluation_order/encode_with_signature.sol | FileCheck %s

// CHECK: sol.func @{{.*memorySignature.*}}
// CHECK:   %[[MEMORY_SIGNATURE:.*]] = sol.load %{{.*}} : !sol.ptr<!sol.string<Memory>, Stack>, !sol.string<Memory>
// CHECK:   %[[MUTATED:.*]] = sol.call @{{.*mutate.*}}
// CHECK:   sol.encode selector(%[[MEMORY_SIGNATURE]] : !sol.string<Memory>) %[[MUTATED]] : (ui256) -> !sol.string<Memory>

// CHECK: sol.func @{{.*storageSignature.*}}
// CHECK:   %[[SIGNATURE:.*]] = sol.addr_of @signature
// CHECK:   %[[ARGUMENT:.*]] = sol.call @{{.*rename.*}}
// CHECK:   sol.encode selector(%[[SIGNATURE]] : !sol.string<Storage>) %[[ARGUMENT]] : (ui256) -> !sol.string<Memory>
