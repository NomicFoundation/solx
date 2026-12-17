//! { "cases": [ {
//!     "name": "default",
//!     "inputs": [
//!         {
//!             "method": "main",
//!             "calldata": [
//!             ]
//!         }
//!     ],
//!     "expected": [
//!         "10",
//!         "0"
//!     ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.32;

// solc accepts no deeper base. This one puts the array's last element one
// slot before the end of storage. It is the closest reachable relative of
// the LostStorageArrayWriteOnSlotOverflow shape, fixed upstream in 0.8.32.
// The clearing loop must clear all four slots at this boundary.
contract Test layout at 115792089237316195423570985008687907853269984665640564039457584007913129639931 {
    uint256[4] internal values;

    function main() external returns (uint256 filled, uint256 cleared) {
        for (uint256 index = 0; index < values.length; index++) {
            values[index] = index + 1;
        }
        for (uint256 index = 0; index < values.length; index++) {
            filled += values[index];
        }
        delete values;
        for (uint256 index = 0; index < values.length; index++) {
            cleared += values[index];
        }
    }
}
