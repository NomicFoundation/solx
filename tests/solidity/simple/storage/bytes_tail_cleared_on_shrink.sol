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
//!         "0",
//!         "40"
//!     ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.15;

// Shrinking a long storage bytes value must clear its tail slots. The bytes
// a later push() grows back into must read zero, not the old data. This is
// the DirtyBytesArrayToStorage shape, fixed upstream in 0.8.15.
contract Test {
    bytes internal buffer;

    function main() external returns (uint256 dirty, uint256 length) {
        bytes memory long = new bytes(100);
        for (uint256 index = 0; index < long.length; index++) {
            long[index] = 0xAA;
        }
        buffer = long;
        buffer = hex"111111";
        while (buffer.length < 40) {
            buffer.push();
        }
        for (uint256 index = 3; index < buffer.length; index++) {
            dirty += uint8(buffer[index]);
        }
        length = buffer.length;
    }
}
