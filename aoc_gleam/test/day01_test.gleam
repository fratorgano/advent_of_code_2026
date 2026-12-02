import day01
import gleeunit
import helper

pub fn main() {
  gleeunit.main()
}

pub fn basic_test() {
  assert 186_276 == day01.part1(test_input_1())
}

fn test_input_1() {
  helper.split_input(
    "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
  )
}
