//! {
//!     "modes": [
//!         "E"
//!     ],
//!     "cases": [
//!         {
//!             "name": "default",
//!             "inputs": [
//!                 {
//!                     "method": "m(address,address,uint256)",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [
//!                         "0",
//!                         "0",
//!                         "1"
//!                     ],
//!                     "expected": [
//!                         "4"
//!                     ]
//!                 }
//!             ]
//!         }
//!     ]
//! }
// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
  mapping(address => uint) private m0;
  mapping(address => mapping(address => uint)) private m1;

  function m(address a, address b, uint c) public returns (uint) {
    m0[a] = c;
    m1[a][b] = c + 2;
    return m0[a] + m1[a][b];
  }
}
