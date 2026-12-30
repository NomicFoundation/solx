//! {
//!     "modes": [
//!         "E"
//!     ],
//!     "cases": [
//!         {
//!             "name": "default",
//!             "inputs": [
//!                 {
//!                     "method": "for_brk(uint256,uint256)",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [
//!                         "20",
//!                         "10"
//!                     ],
//!                     "expected": [
//!                         "1024"
//!                     ]
//!                 },
//!                 {
//!                     "method": "while_cont(uint256)",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [
//!                         "10"
//!                     ],
//!                     "expected": [
//!                         "22"
//!                     ]
//!                 }
//!             ]
//!         }
//!     ]
//! }
// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {

  function for_brk(uint a, uint b) public returns (uint) {
    uint r = 1;
    for (uint i = 0; i < a; ++i) {
      if (i == b)
        break;
      r += r;
    }
    return r;
  }

  function while_cont(uint a) public returns (uint) {
    uint r = 1;
    do {
      r = 2;
    } while (false);

    uint i = 0;
    while (i < a) {
      if (i < 99) {
        r += 2;
        i += 1;
        continue;
      }
      r = 3;
    }
    return r;
  }
}
