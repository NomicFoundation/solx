// SPDX-License-Identifier: MIT

pragma solidity >=0.8.7;

contract BaseFee {
    function get() public view returns (uint256) {
        return block.basefee;
    }
}
