//! { "modes": [ "E" ], "cases": [ {
//!     "name": "constant",
//!     "inputs": [ { "method": "narrowed", "calldata": [] } ],
//!     "expected": [ "0x1ff" ]
//! }, {
//!     "name": "signed_to_unsigned",
//!     "inputs": [ { "method": "signedToUnsigned", "calldata": [] } ],
//!     "expected": [ "0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff" ]
//! }, {
//!     "name": "unsigned_to_signed",
//!     "inputs": [ { "method": "unsignedToSigned", "calldata": [] } ],
//!     "expected": [ "0xff" ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
  uint16 constant C = 0x1ff;
  int8 constant N8 = -1;
  uint8 constant U8 = 0xff;

  function narrowed() external pure returns (uint256 r) {
    uint8 y = uint8(C);
    assembly { r := y }
  }

  function signedToUnsigned() external pure returns (uint256 r) {
    uint8 y = uint8(N8);
    assembly { r := y }
  }

  function unsignedToSigned() external pure returns (uint256 r) {
    int8 y = int8(U8);
    assembly { r := y }
  }
}
