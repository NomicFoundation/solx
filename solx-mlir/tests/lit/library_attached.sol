// RUN: slang --emit-mlir=sol %s | FileCheck %s

// CHECK: sol.func @{{.*external_pointer.*}}
// CHECK:   %[[POINTER:.*]] = sol.ext_func_constant
// CHECK:   sol.call @{{.*invoke.*}}(%[[POINTER]]) : (!sol.ext_func_ref<(ui256) -> ui256>) -> ()

// CHECK: sol.func @{{.*free_function.*}}
// CHECK:   %[[LOADED:.*]] = sol.load
// CHECK:   %[[RECEIVER:.*]] = sol.cleanup %[[LOADED]] : ui256
// CHECK:   sol.call @{{.*double.*}}(%[[RECEIVER]]) : (ui256) -> ui256

// CHECK: sol.func @{{.*named.*}}
// CHECK:   sol.constant 4 : ui8
// CHECK:   %[[LOADED:.*]] = sol.load
// CHECK:   %[[RECEIVER:.*]] = sol.cleanup %[[LOADED]] : ui256
// CHECK:   sol.call @{{.*bump.*}}(%[[RECEIVER]], %{{.*}}) : (ui256, ui256) -> ui256

// CHECK: sol.func @{{.*narrow.*}}
// CHECK:   %[[NARROWED:.*]] = sol.cast %{{.*}} : ui256 to ui8
// CHECK:   %[[RECEIVER:.*]] = sol.cleanup %[[NARROWED]] : ui8
// CHECK:   sol.call @{{.*low.*}}(%[[RECEIVER]]) : (ui8) -> ()

// CHECK: sol.func @{{.*plain.*}}
// CHECK:   %[[ARG:.*]] = sol.cast
// CHECK:   %[[LOADED:.*]] = sol.load
// CHECK:   %[[RECEIVER:.*]] = sol.cleanup %[[LOADED]] : ui256
// CHECK:   sol.call @{{.*bump.*}}(%[[RECEIVER]], %[[ARG]]) : (ui256, ui256) -> ui256

// CHECK: sol.func @{{.*storage_receiver.*}}
// CHECK:   %[[BOX:.*]] = sol.addr_of @{{.*stored.*}} : !sol.struct<(ui256), Storage>
// CHECK:   sol.call @{{.*fill.*}}(%[[BOX]], %{{.*}}) : (!sol.struct<(ui256), Storage>, ui256) -> ()

function double(uint256 a) pure returns (uint256) {
    return a * 2;
}

library Lib {
    struct Box {
        uint256 value;
    }

    function bump(uint256 a, uint256 b) internal pure returns (uint256) {
        return a + b;
    }

    function fill(Box storage box, uint256 value) internal {
        box.value = value;
    }

    function low(uint8 a) internal pure {}

    function invoke(function(uint256) external pure returns (uint256) f) internal pure {}
}

contract User {
    using Lib for uint256;
    using Lib for uint8;
    using Lib for function(uint256) external pure returns (uint256);
    using Lib for Lib.Box;
    using {double} for uint256;

    Lib.Box stored;

    function plain(uint256 x) public pure returns (uint256) {
        return x.bump(1);
    }

    function named(uint256 x) public pure returns (uint256) {
        return x.bump({b: 4});
    }

    function storage_receiver(uint256 x) public {
        stored.fill(x);
    }

    function free_function(uint256 x) public pure returns (uint256) {
        return x.double();
    }

    function narrow(uint256 x) public pure {
        uint8(x).low();
    }

    function identity(uint256) external pure returns (uint256) {}

    function external_pointer() public view {
        this.identity.invoke();
    }
}
