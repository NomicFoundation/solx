//! { "cases": [ {
//!     "name": "calldata_uint",
//!     "inputs": [ { "method": "copyUint", "calldata": [ "0x20", "1", "256" ] } ],
//!     "expected": { "return_data": [], "exception": true }
//! }, {
//!     "name": "calldata_int",
//!     "inputs": [ { "method": "copyInt", "calldata": [ "0x20", "1", "128" ] } ],
//!     "expected": { "return_data": [], "exception": true }
//! }, {
//!     "name": "calldata_bytes",
//!     "inputs": [ { "method": "copyBytes", "calldata": [ "0x20", "1", "0x100000000000000000000000000000000" ] } ],
//!     "expected": { "return_data": [], "exception": true }
//! }, {
//!     "name": "memory_int",
//!     "inputs": [ { "method": "copyDirtyMemory", "calldata": [] } ],
//!     "expected": [ "-128" ]
//! }, {
//!     "name": "storage_int",
//!     "inputs": [ { "method": "copyStorage", "calldata": [] } ],
//!     "expected": [ "-1" ]
//! }, {
//!     "name": "storage_packed_int",
//!     "inputs": [ { "method": "copyPackedStorage", "calldata": [] } ],
//!     "expected": [ "-1" ]
//! }, {
//!     "name": "storage_packed_to_unpacked_int",
//!     "inputs": [ { "method": "copyPackedStorageToUnpacked", "calldata": [] } ],
//!     "expected": [ "-1" ]
//! }, {
//!     "name": "memory_bool",
//!     "inputs": [ { "method": "copyDirtyMemoryBool", "calldata": [] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "memory_enum",
//!     "inputs": [ { "method": "copyDirtyMemoryEnum", "calldata": [] } ],
//!     "expected": { "return_data": [ "0x4e487b7100000000000000000000000000000000000000000000000000000000", "0x0000002100000000000000000000000000000000000000000000000000000000" ], "exception": true }
//! }, {
//!     "name": "storage_unpacked_int",
//!     "inputs": [ { "method": "copyDirtyStorage", "calldata": [] } ],
//!     "expected": [ "0xffffffffffffffffffffffffffffffff01" ]
//! }, {
//!     "name": "storage_unpacked_bytes",
//!     "inputs": [ { "method": "copyDirtyStorageBytes", "calldata": [] } ],
//!     "expected": [ "0xffffffffffffffffffffffffffffffffffffff01" ]
//! }, {
//!     "name": "calldata_uint_to_memory",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "copyUintToMemory", "calldata": [ "0x20", "1", "256" ] } ],
//!     "expected": [ "0x20", "1", "0" ]
//! }, {
//!     "name": "calldata_int_to_memory",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "copyIntToMemory", "calldata": [ "0x20", "1", "128" ] } ],
//!     "expected": [ "0x20", "1", "-128" ]
//! }, {
//!     "name": "calldata_uint_raw",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "rawUint", "calldata": [ "0x20", "1", "256" ] } ],
//!     "expected": [ "256" ]
//! }, {
//!     "name": "calldata_bytes_raw",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "rawBytes", "calldata": [ "0x20", "1", "0x12345678ffffffffffffffffffffffffffffffffffffffffffffffffffffffff" ] } ],
//!     "expected": [ "0x12345678ffffffffffffffffffffffffffffffffffffffffffffffffffffffff" ]
//! }, {
//!     "name": "calldata_enum_raw",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "rawEnum", "calldata": [ "0x20", "1", "5" ] } ],
//!     "expected": [ "5" ]
//! }, {
//!     "name": "calldata_ext_func_raw",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "rawExtFunc", "calldata": [ "0x20", "1", "0x1111111111111111111111111111111111111111222222223333333333333333" ] } ],
//!     "expected": [ "0x1111111111111111111111111111111111111111222222223333333333333333" ]
//! }, {
//!     "name": "calldata_rows_raw",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "rawRows", "calldata": [ "0x20", "1", "256", "257" ] } ],
//!     "expected": [ "256", "257" ]
//! }, {
//!     "name": "calldata_struct_to_memory",
//!     "inputs": [ { "method": "copyStructToMemory", "calldata": [ "0x20", "1", "256", "0" ] } ],
//!     "expected": { "return_data": [], "exception": true }
//! }, {
//!     "name": "calldata_struct_to_memory_clean",
//!     "inputs": [ { "method": "copyStructToMemory", "calldata": [ "0x20", "1", "1", "2" ] } ],
//!     "expected": [ "0x20", "1", "1", "2" ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

// An array copy into storage reads the source element as its own type: a dirty
// calldata element reverts, a dirty memory enum panics, any other dirty memory
// element is canonicalized, a storage element is sign-extended before it is
// widened, and a storage element alone in its slot is masked to its storage
// bytes. A calldata array of scalars copied into memory is a raw calldatacopy,
// row by row for static rows: a dirty element stays dirty until the ABI encoder
// cleans it. A calldata struct is decoded, which validates every member.
contract Test {
  enum E { A, B, C }

  struct S {
    uint8[2] values;
  }

  uint16[] s16;
  int8[] si8;
  int16[] si16;
  bytes16[] sb16;
  int136[] si136;
  int256[] si256;
  bytes20[] sb20;
  bool[] sb;
  E[] se;
  int136[] di136;
  bytes20[] db20;

  function copyUint(uint8[] calldata a) external {
    s16 = a;
  }

  function copyInt(int8[] calldata a) external {
    si16 = a;
  }

  function copyBytes(bytes15[] calldata a) external {
    sb16 = a;
  }

  function copyDirtyMemory() external returns (int16) {
    int8[] memory a = new int8[](1);
    // -128 as int8
    assembly { mstore(add(a, 32), 0x80) }
    si16 = a;
    return si16[0];
  }

  function copyStorage() external returns (int256) {
    si136.push(-1);
    si256 = si136;
    return si256[0];
  }

  function copyPackedStorage() external returns (int16) {
    si8.push(-1);
    si16 = si8;
    return si16[0];
  }

  function copyPackedStorageToUnpacked() external returns (int136) {
    si8.push(-1);
    si136 = si8;
    return si136[0];
  }

  function copyDirtyMemoryBool() external returns (bool) {
    bool[] memory a = new bool[](1);
    assembly { mstore(add(a, 32), 0x100) }
    sb = a;
    return sb[0];
  }

  function copyDirtyMemoryEnum() external {
    E[] memory a = new E[](1);
    assembly { mstore(add(a, 32), 3) }
    se = a;
  }

  function copyDirtyStorage() external returns (bytes32 r) {
    si136.push(1);
    assembly {
      mstore(0, si136.slot)
      sstore(keccak256(0, 32), not(0xfe))
    }
    di136 = si136;
    assembly {
      mstore(0, di136.slot)
      r := sload(keccak256(0, 32))
    }
  }

  function copyDirtyStorageBytes() external returns (bytes32 r) {
    sb20.push(bytes20(uint160(1)));
    assembly {
      mstore(0, sb20.slot)
      sstore(keccak256(0, 32), not(0xfe))
    }
    db20 = sb20;
    assembly {
      mstore(0, db20.slot)
      r := sload(keccak256(0, 32))
    }
  }

  function copyUintToMemory(uint8[] calldata a) external pure returns (uint8[] memory) {
    return a;
  }

  function copyIntToMemory(int8[] calldata a) external pure returns (int8[] memory) {
    return a;
  }

  function copyStructToMemory(S[] calldata a) external pure returns (S[] memory) {
    return a;
  }

  function rawUint(uint8[] calldata a) external pure returns (uint256 r) {
    uint8[] memory m = a;
    assembly { r := mload(add(m, 0x20)) }
  }

  function rawBytes(bytes4[] calldata a) external pure returns (uint256 r) {
    bytes4[] memory m = a;
    assembly { r := mload(add(m, 0x20)) }
  }

  function rawEnum(E[] calldata a) external pure returns (uint256 r) {
    E[] memory m = a;
    assembly { r := mload(add(m, 0x20)) }
  }

  function rawExtFunc(function() external[] calldata a) external pure returns (uint256 r) {
    function() external[] memory m = a;
    assembly { r := mload(add(m, 0x20)) }
  }

  function rawRows(uint8[2][] calldata a) external pure returns (uint256 r0, uint256 r1) {
    uint8[2][] memory m = a;
    assembly {
      let row := mload(add(m, 0x20))
      r0 := mload(row)
      r1 := mload(add(row, 0x20))
    }
  }
}
