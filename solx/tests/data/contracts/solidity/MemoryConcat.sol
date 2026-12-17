// SPDX-License-Identifier: MIT

pragma solidity >=0.8.12;

contract MemoryConcat {
    function concat(string memory left, string memory right) public pure returns (string memory) {
        return string.concat(left, right);
    }
}
