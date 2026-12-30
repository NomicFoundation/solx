// RUN: slang --emit-mlir=sol %s | FileCheck %s

// CHECK: sol.func @{{.*ternary_literal_arms.*}}(%{{.*}}: i1) -> ui256
// CHECK:   sol.if %{{.*}} {
// CHECK:     sol.constant 1 : ui8
// CHECK:   } else {
// CHECK:     sol.constant 2 : ui8
// CHECK:   }
// CHECK:   sol.cast %{{.*}} : ui8 to ui256

// CHECK: sol.func @{{.*ternary_nested.*}}
// CHECK:   sol.if %{{.*}} {
// CHECK:     sol.if %{{.*}} {

// CHECK: sol.func @{{.*ternary_scalar.*}}(%{{.*}}: i1, %{{.*}}: ui256, %{{.*}}: ui256) -> ui256
// CHECK:   sol.if %{{.*}} {
// CHECK:     sol.store %{{.*}}, %[[SLOT:.*]] : ui256, !sol.ptr<ui256, Stack>
// CHECK:   } else {
// CHECK:     sol.store %{{.*}}, %[[SLOT]] : ui256, !sol.ptr<ui256, Stack>
// CHECK:   }
// CHECK:   sol.load %[[SLOT]] : !sol.ptr<ui256, Stack>, ui256

// CHECK: sol.func @{{.*ternary_statement.*}}
// CHECK:   sol.if %{{.*}} {
// CHECK:     sol.call @{{.*effect_a.*}}()
// CHECK:     sol.yield
// CHECK:   } else {
// CHECK:     sol.call @{{.*effect_b.*}}()
// CHECK:     sol.yield
// CHECK:   }

// CHECK: sol.func @{{.*ternary_string.*}}(%{{.*}}: i1) -> !sol.string<Memory>
// CHECK:   sol.alloca : !sol.ptr<!sol.string<Memory>, Stack>
// CHECK:   %[[STR_SLOT:.*]] = sol.alloca : !sol.ptr<!sol.string<Memory>, Stack>
// CHECK:   sol.if
// CHECK:     %[[Y:.*]] = sol.string_lit "yes" -> !sol.string<Memory>
// CHECK:     sol.store %[[Y]], %[[STR_SLOT]] : !sol.string<Memory>, !sol.ptr<!sol.string<Memory>, Stack>
// CHECK:     %[[N:.*]] = sol.string_lit "no" -> !sol.string<Memory>
// CHECK:     sol.store %[[N]], %[[STR_SLOT]] : !sol.string<Memory>, !sol.ptr<!sol.string<Memory>, Stack>

// CHECK: sol.func @{{.*ternary_tuple_nested.*}}(%{{.*}}: i1) -> (si256, i1, ui256, ui256)
// CHECK:   %[[FIRST:.*]] = sol.alloca : !sol.ptr<si8, Stack>
// CHECK:   %[[SECOND:.*]] = sol.alloca : !sol.ptr<i1, Stack>
// CHECK:   %[[THIRD:.*]] = sol.alloca : !sol.ptr<ui8, Stack>
// CHECK:   %[[FOURTH:.*]] = sol.alloca : !sol.ptr<ui8, Stack>
// CHECK:   sol.if %{{.*}} {
// CHECK:     sol.store %{{.*}}, %[[FIRST]] : si8, !sol.ptr<si8, Stack>
// CHECK:     sol.store %{{.*}}, %[[SECOND]] : i1, !sol.ptr<i1, Stack>
// CHECK:     sol.store %{{.*}}, %[[THIRD]] : ui8, !sol.ptr<ui8, Stack>
// CHECK:     sol.store %{{.*}}, %[[FOURTH]] : ui8, !sol.ptr<ui8, Stack>
// CHECK:   } else {
// CHECK:     sol.store %{{.*}}, %[[FIRST]] : si8, !sol.ptr<si8, Stack>
// CHECK:     sol.store %{{.*}}, %[[SECOND]] : i1, !sol.ptr<i1, Stack>
// CHECK:     sol.store %{{.*}}, %[[THIRD]] : ui8, !sol.ptr<ui8, Stack>
// CHECK:     sol.store %{{.*}}, %[[FOURTH]] : ui8, !sol.ptr<ui8, Stack>
// CHECK:   }
// CHECK:   sol.load %[[FIRST]] : !sol.ptr<si8, Stack>, si8
// CHECK:   sol.load %[[SECOND]] : !sol.ptr<i1, Stack>, i1
// CHECK:   sol.load %[[THIRD]] : !sol.ptr<ui8, Stack>, ui8
// CHECK:   sol.load %[[FOURTH]] : !sol.ptr<ui8, Stack>, ui8

contract C {
    function ternary_scalar(bool c, uint256 a, uint256 b) public pure returns (uint256) {
        return c ? a : b;
    }

    function ternary_literal_arms(bool c) public pure returns (uint256) {
        return c ? 1 : 2;
    }

    function ternary_string(bool c) public pure returns (string memory) {
        return c ? "yes" : "no";
    }

    function ternary_nested(bool c1, bool c2, uint256 a, uint256 b, uint256 d)
        public
        pure
        returns (uint256)
    {
        return c1 ? (c2 ? a : b) : d;
    }

    function effect_a() internal pure {}

    function effect_b() internal pure {}

    function ternary_statement(bool c) public pure {
        c ? effect_a() : effect_b();
    }

    function ternary_tuple_nested(bool c) public pure returns (int256 a, bool b, uint256 d, uint256 e) {
        ((a, (b, d)), e) = c ? ((int8(-1), (true, 3)), 4) : ((int8(-5), (false, 7)), 8);
    }
}
