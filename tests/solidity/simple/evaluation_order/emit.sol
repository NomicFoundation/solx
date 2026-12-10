//! { "modes": [ "E" ], "cases": [ {
//!     "name": "indexed",
//!     "inputs": [ { "method": "indexedArguments", "calldata": [] } ],
//!     "expected": { "return_data": [ "21" ], "events": [ { "topics": [ "0xa35c51d50c6df200ed4206af91013d98532403835d8ccef2d52c1d76a402dae8", "1", "2" ], "values": [] } ] }
//! }, {
//!     "name": "indexed_reference",
//!     "inputs": [ { "method": "indexedReference", "calldata": [] } ],
//!     "expected": { "return_data": [], "events": [ { "topics": [ "0xa0b215eeaeda1f2b5a046e36a6817e1c3b44b95abfc4236dc18317e6d0c54324", "0xb10e2d527612073b26eecdfd717e6a320cf44b4afac2b0732d9fcbe2b7fa0cf6" ], "values": [ "7" ] } ] }
//! }, {
//!     "name": "copy",
//!     "inputs": [ { "method": "copy", "calldata": [] } ],
//!     "expected": { "return_data": [], "events": [ { "topics": [ "0xa1fba123b3e5154c21b3b49d694f05d20a0856f55ce0a5fa2c12b2bb2903ac16" ], "values": [ "64", "1", "1", "77" ] } ] }
//! }, {
//!     "name": "indexed_reference_order",
//!     "inputs": [ { "method": "indexedReferenceOrder", "calldata": [] } ],
//!     "expected": { "return_data": [], "events": [ { "topics": [ "0xe4d1b8460b95d210e181dac706a42a883cb965bc0df74ac715fc22a156e41687", "7", "0xb10e2d527612073b26eecdfd717e6a320cf44b4afac2b0732d9fcbe2b7fa0cf6" ], "values": [] } ] }
//! }, {
//!     "name": "indexed_strings",
//!     "inputs": [ { "method": "indexedStrings", "calldata": [ "0x20", "4", "0x736f6c7800000000000000000000000000000000000000000000000000000000" ] } ],
//!     "expected": { "return_data": [], "events": [ { "topics": [ "0x915ade3d24d40e9170d132c855ee9da5a381b8ccd7b63d9e6126ee298bf37b1d", "0x8b904e9a94975df70f5804cc15ba7d249cd814144885fecb68de56c7f5d1e627" ], "values": [] }, { "topics": [ "0x915ade3d24d40e9170d132c855ee9da5a381b8ccd7b63d9e6126ee298bf37b1d", "0xc73d8be8d77a20cc362ff7a5cb5fc1dd0c539085c40661ed574782dd1119f9a5" ], "values": [] }, { "topics": [ "0x915ade3d24d40e9170d132c855ee9da5a381b8ccd7b63d9e6126ee298bf37b1d", "0x8b904e9a94975df70f5804cc15ba7d249cd814144885fecb68de56c7f5d1e627" ], "values": [] } ] }
//! }, {
//!     "name": "indexed_storage_shapes",
//!     "inputs": [ { "method": "indexedStorageShapes", "calldata": [] } ],
//!     "expected": { "return_data": [], "events": [ { "topics": [ "0x107db26128623483bc0284e69d6afa734ecbb630dcca79fd2f92585cfd42d46e", "0xb10e2d527612073b26eecdfd717e6a320cf44b4afac2b0732d9fcbe2b7fa0cf6" ], "values": [ "1" ] }, { "topics": [ "0xd28a0bee7f404df2b98126af4122505d6d96f62ed06b09030508a09027464d29", "0xaf18b2fc0a5bf3a8145d522a115ff0e7208b4bf9aad2dca0a300084b2b8b3f76" ], "values": [ "2" ] }, { "topics": [ "0x4131567e23c0a79b0c4e6091417cf455d3eace7e044c5ab68cb9df5eafdcd993", "0x405787fa12a823e0f2b7631cc41b3ba8828b3321ca811111fa75cd3aa3bb5ace" ], "values": [ "3" ] } ] }
//! }, {
//!     "name": "indexed_enum",
//!     "inputs": [ { "method": "indexedEnum", "calldata": [] } ],
//!     "expected": { "return_data": [ "0x4e487b7100000000000000000000000000000000000000000000000000000000", "0x0000002100000000000000000000000000000000000000000000000000000000" ], "exception": true }
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    struct S { uint256 a; string b; }
    enum Choice { First, Second }

    uint256 order;
    uint256[] array;
    string shortName = "solx";
    string longName = "solx compiles Solidity with Slang and LLVM";
    uint8[] small;
    S s;
    uint256[][] nested;

    event Indexed(uint256 indexed first, uint256 indexed second);
    event Hashed(uint256[] indexed values, uint256 value);
    event Copied(uint256[] values, uint256 length);
    event Pair(uint256 indexed value, uint256[] indexed values);
    event Named(string indexed name);
    event Small(uint256 n, uint8[] indexed values);
    event Struct(uint256 n, S indexed value);
    event Nested(uint256 n, uint256[][] indexed values);
    event Chosen(uint256 indexed value, Choice indexed choice);

    function t(uint256 n) internal returns (uint256) {
        order = order * 10 + n;
        return n;
    }

    function mutate(uint256[] memory values) internal pure returns (uint256) {
        values[0] = 99;
        return 7;
    }

    function grow() internal returns (uint256) {
        array.push(77);
        return array.length;
    }

    function f() internal returns (uint256) { small.push(255); return 1; }
    function g() internal returns (uint256) { s.b = "x"; return 2; }
    function h() internal returns (uint256) { nested[0].push(3); return 3; }

    function fail() internal pure returns (uint256) {
        revert("fail");
    }

    function indexedArguments() public returns (uint256) {
        order = 0;
        emit Indexed(t(1), t(2));
        return order;
    }

    function indexedReference() public {
        uint256[] memory values = new uint256[](1);
        values[0] = 1;
        emit Hashed(values, mutate(values));
    }

    function copy() public {
        emit Copied(array, grow());
    }

    function indexedReferenceOrder() public {
        uint256[] memory values = new uint256[](1);
        values[0] = 1;
        emit Pair(mutate(values), values);
    }

    function indexedStrings(string calldata name) public {
        emit Named(shortName);
        emit Named(longName);
        emit Named(name);
    }

    function indexedStorageShapes() public {
        small.push(1);
        s = S(3, "solx");
        nested.push();
        nested[0].push(2);
        emit Small(f(), small);
        emit Struct(g(), s);
        emit Nested(h(), nested);
    }

    function indexedEnum() public {
        Choice dirty;
        assembly {
            dirty := 2
        }
        emit Chosen(fail(), dirty);
    }
}
