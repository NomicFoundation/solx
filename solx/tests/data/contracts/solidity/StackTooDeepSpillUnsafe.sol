// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract Test {
    uint256 public s;

    function w0(uint256 a) public returns (uint256) {
        assembly {
            mstore(0x80, a)
        }
      unchecked {
        uint256 v0 = a + 0;
        uint256 v1 = a + 1;
        uint256 v2 = a + 2;
        uint256 v3 = a + 3;
        uint256 v4 = a + 4;
        uint256 v5 = a + 5;
        uint256 v6 = a + 6;
        uint256 v7 = a + 7;
        uint256 v8 = a + 8;
        uint256 v9 = a + 9;
        uint256 v10 = a + 10;
        uint256 v11 = a + 11;
        uint256 v12 = a + 12;
        uint256 v13 = a + 13;
        uint256 v14 = a + 14;
        uint256 v15 = a + 15;
        uint256 v16 = a + 16;
        uint256 v17 = a + 17;
        uint256 v18 = a + 18;
        uint256 v19 = a + 19;
        uint256 v20 = a + 20;
        uint256 v21 = a + 21;
        uint256 v22 = a + 22;
        uint256 v23 = a + 23;
        uint256 v24 = a + 24;
        uint256 v25 = a + 25;
        uint256 v26 = a + 26;
        uint256 v27 = a + 27;
        for (uint256 i = 0; i < 3; i++) {
            v0 = v0 * 0x1122334455 + uint256(keccak256(abi.encode(v5, i)));
            v1 = v1 * 0x1122334455 + uint256(keccak256(abi.encode(v6, i)));
            v2 = v2 * 0x1122334455 + uint256(keccak256(abi.encode(v7, i)));
            v3 = v3 * 0x1122334455 + uint256(keccak256(abi.encode(v8, i)));
            v4 = v4 * 0x1122334455 + uint256(keccak256(abi.encode(v9, i)));
            v5 = v5 * 0x1122334455 + uint256(keccak256(abi.encode(v10, i)));
            v6 = v6 * 0x1122334455 + uint256(keccak256(abi.encode(v11, i)));
            v7 = v7 * 0x1122334455 + uint256(keccak256(abi.encode(v12, i)));
            v8 = v8 * 0x1122334455 + uint256(keccak256(abi.encode(v13, i)));
            v9 = v9 * 0x1122334455 + uint256(keccak256(abi.encode(v14, i)));
            v10 = v10 * 0x1122334455 + uint256(keccak256(abi.encode(v15, i)));
            v11 = v11 * 0x1122334455 + uint256(keccak256(abi.encode(v16, i)));
            v12 = v12 * 0x1122334455 + uint256(keccak256(abi.encode(v17, i)));
            v13 = v13 * 0x1122334455 + uint256(keccak256(abi.encode(v18, i)));
            v14 = v14 * 0x1122334455 + uint256(keccak256(abi.encode(v19, i)));
            v15 = v15 * 0x1122334455 + uint256(keccak256(abi.encode(v20, i)));
            v16 = v16 * 0x1122334455 + uint256(keccak256(abi.encode(v21, i)));
            v17 = v17 * 0x1122334455 + uint256(keccak256(abi.encode(v22, i)));
            v18 = v18 * 0x1122334455 + uint256(keccak256(abi.encode(v23, i)));
            v19 = v19 * 0x1122334455 + uint256(keccak256(abi.encode(v24, i)));
            v20 = v20 * 0x1122334455 + uint256(keccak256(abi.encode(v25, i)));
            v21 = v21 * 0x1122334455 + uint256(keccak256(abi.encode(v26, i)));
            v22 = v22 * 0x1122334455 + uint256(keccak256(abi.encode(v27, i)));
            v23 = v23 * 0x1122334455 + uint256(keccak256(abi.encode(v0, i)));
            v24 = v24 * 0x1122334455 + uint256(keccak256(abi.encode(v1, i)));
            v25 = v25 * 0x1122334455 + uint256(keccak256(abi.encode(v2, i)));
            v26 = v26 * 0x1122334455 + uint256(keccak256(abi.encode(v3, i)));
            v27 = v27 * 0x1122334455 + uint256(keccak256(abi.encode(v4, i)));
        }
        s = v0 + v1 + v2 + v3 + v4 + v5 + v6 + v7 + v8 + v9 + v10 + v11 + v12 + v13 + v14 + v15 + v16 + v17 + v18 + v19 + v20 + v21 + v22 + v23 + v24 + v25 + v26 + v27; return s;
      }
    }
}
