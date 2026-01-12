// 1. 两数之和

// 给定一个整数数组 nums 和一个整数目标值 target，请你在该数组中找出和为目标值target 的那两个整数，并返回它们的数组下标。
// 你可以假设每种输入只会对应一个答案，并且你不能使用两次相同的元素。
// 你可以按任意顺序返回答案。

// 示例 1：
// 输入：nums = [2,7,11,15], target = 9
// 输出：[0,1]
// 解释：因为 nums[0] + nums[1] == 9 ，返回 [0, 1] 。

// 示例 2：
// 输入：nums = [3,2,4], target = 6
// 输出：[1,2]

// 示例 3：
// 输入：nums = [3,3], target = 6
// 输出：[0,1]

// 提示：
// 只会存在一个有效答案

// 思路：
// 我们遍历数组，在访问每个元素 nums[i] 时：计算我们需要找的“配对值”：complement=target−nums[i]。
// 1. 检查哈希表中是否已经存在这个 complement。
// 2. 如果存在，说明找到了答案，返回 complement 的下标和当前下标 i。
// 3. 如果不存在，将当前值 nums[i] 作为 Key，下标 i 作为 Value 存入哈希表。

// 启发：
// 当你遇到以下特征的题目时，应该第一时间联想到 HashMap：
// 1. 需要在集合中频繁查找某个特定的值。
// 2. 需要记录某个值出现的次数或位置。
// 3. 题目涉及到“配对”、“重复”或“唯一性”判断。

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut map = HashMap::with_capacity(nums.len());
        for (i, &value) in nums.iter().enumerate() {
            let complement = target - value;
            if let Some(&index) = map.get(&complement) {
                return vec![index as i32, i as i32];
            }
            map.insert(value, i);
        }
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*; // 引入上面的 Solution

    #[test]
    fn test() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
        assert_eq!(Solution::two_sum(vec![3, 2, 4], 6), vec![1, 2]);
        assert_eq!(Solution::two_sum(vec![3, 3], 6), vec![0, 1]);
    }
}
