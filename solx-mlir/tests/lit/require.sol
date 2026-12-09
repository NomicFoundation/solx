// RUN: slang --emit-mlir=sol %s | FileCheck %s

// CHECK: sol.func @{{.*check.*}}
// CHECK:   %[[COND:.*]] = sol.cmp gt
// CHECK:   sol.require %[[COND]]{{$}}

// CHECK: sol.func @{{.*check_error.*}}
// CHECK:   %[[COND:.*]] = sol.cmp gt
// CHECK:   sol.require %[[COND]], "MyError(uint256)"(%{{.*}} : ui256) {call}

// CHECK: sol.func @{{.*check_library_error.*}}
// CHECK:   %[[COND:.*]] = sol.cmp gt
// CHECK:   sol.require %[[COND]], "LibraryError(uint256)"(%{{.*}} : ui256) {call}

// CHECK: sol.func @{{.*check_msg.*}}
// CHECK:   %[[COND:.*]] = sol.cmp gt
// CHECK:   sol.require %[[COND]], "must be positive"{{$}}

// CHECK: sol.func @{{.*check_msg_parenthesized.*}}
// CHECK:   %[[COND:.*]] = sol.cmp gt
// CHECK:   sol.require %[[COND]], "must be at least one"{{$}}

// CHECK: sol.func @{{.*check_named_arguments.*}}
// CHECK:   %[[OK:.*]] = sol.load
// CHECK:   %[[CA:.*]] = sol.constant 11
// CHECK:   %[[A:.*]] = sol.cast %[[CA]]
// CHECK:   %[[CB:.*]] = sol.constant 99
// CHECK:   %[[B:.*]] = sol.cast %[[CB]]
// CHECK:   sol.require %[[OK]], "MyErr(uint256,uint256)"(%[[A]], %[[B]] : ui256, ui256) {call}

error MyError(uint256 x);

library Library {
    error LibraryError(uint256 x);
}

contract C {
    error MyErr(uint256 a, uint256 b);

    function check(uint256 x) public pure returns (uint256) {
        require(x > 0);
        return x;
    }

    function check_msg(uint256 x) public pure returns (uint256) {
        require(x > 0, "must be positive");
        return x;
    }

    function check_msg_parenthesized(uint256 x) public pure {
        require(x > 0, ("must be at least one"));
    }

    function check_error(uint256 a) public pure {
        require(a > 0, MyError(a));
    }

    function check_library_error(uint256 a) public pure {
        require(a > 0, Library.LibraryError(a));
    }

    function check_named_arguments(bool ok) public pure {
        require(ok, MyErr({b: 99, a: 11}));
    }
}
