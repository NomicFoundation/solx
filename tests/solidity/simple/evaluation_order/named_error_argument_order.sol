//! { "cases": [ {
//!     "name": "default",
//!     "inputs": [
//!         {
//!             "method": "main",
//!             "calldata": [
//!             ],
//!             "expected": [
//!                 "1"
//!             ]
//!         }
//!     ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.26;

// Named error arguments encode in declaration order. In legacy solc they
// also evaluate in declaration order. Named call and struct arguments do the
// same, named event arguments do not. Each stamp carries its evaluation
// step, so the revert data proves both orders at once. `a` evaluates first
// although `b` is written first. Note that solc's via-IR pipeline differs
// from its own legacy pipeline here. It evaluates in written order.
contract Test {
    error E(uint256 a, uint256 b);

    uint256 internal step;

    function stamp(uint256 value) internal returns (uint256) {
        step += 1;
        return step * 10 + value;
    }

    function boom() external {
        revert E({b: stamp(2), a: stamp(1)});
    }

    function main() external returns (uint256 result) {
        try this.boom() {
            result = 0;
        } catch (bytes memory data) {
            (uint256 a, uint256 b) = abi.decode(slice(data), (uint256, uint256));
            bool selectorMatches = bytes4(data) == E.selector;
            result = (selectorMatches && a == 11 && b == 22) ? 1 : 0;
        }
    }

    function slice(bytes memory data) internal pure returns (bytes memory payload) {
        payload = new bytes(data.length - 4);
        for (uint256 index = 0; index < payload.length; index++) {
            payload[index] = data[index + 4];
        }
    }
}
