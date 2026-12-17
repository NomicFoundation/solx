//! { "cases": [ {
//!     "name": "default",
//!     "inputs": [
//!         {
//!             "method": "main(uint256)",
//!             "calldata": [
//!                 "0"
//!             ],
//!             "expected": [
//!             ]
//!         },
//!         {
//!             "method": "value()",
//!             "calldata": [
//!             ],
//!             "expected": [
//!                 "42"
//!             ]
//!         }
//!     ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.17;

// The StorageWriteRemovalBeforeConditionalTermination shape, fixed upstream
// in 0.8.17. The first store must survive a conditional return() placed
// between it and a later store to the same slot.
contract Test {
    uint256 public value;

    function main(uint256 keep) external {
        value = 42;
        assembly {
            if iszero(keep) {
                return(0, 0)
            }
        }
        value = 7;
    }
}
