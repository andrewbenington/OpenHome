pub fn count_ones(n : u8) -> u8 {

  let mut iter_num = n;
  let mut ones : u8 = 0;
  while iter_num > 0 {
    ones = ones + 1;
    iter_num = iter_num & (iter_num - 1)
  }
  ones
}
