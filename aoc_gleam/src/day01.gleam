import gleam/dict.{type Dict}
import gleam/int
import gleam/io
import gleam/list
import gleam/option.{None, Some}
import gleam/result
import helper

pub fn main() {
  io.println("Hello from aoc_gleam day01!")
  let input = helper.read_input("day01")

  let part1_solution = part1(input)
  io.println("Part 1 solution: " <> int.to_string(part1_solution))

  let part2_solution = part2(input)
  io.println("Part 2 solution: " <> int.to_string(part2_solution))
}

pub fn part1(inputs: List(String)) -> Int {
  parse(inputs)
  |> dict.to_list
  |> list.sort(fn(a, b) { int.compare(b.1, a.1) })
  |> list.take(3)
  |> list.fold(1, fn(acc, new) { acc * new.0 })
}

pub fn part2(inputs: List(String)) -> Int {
  parse(inputs)
  |> dict.to_list
  |> list.sort(fn(a, b) { int.compare(a.1, b.1) })
  |> list.take(3)
  |> list.fold(1, fn(acc, new) { acc * new.0 })
}

fn parse(inputs: List(String)) -> Dict(Int, Int) {
  let increment = fn(x) {
    case x {
      Some(i) -> i + 1
      None -> 0
    }
  }
  inputs
  |> list.fold(dict.new(), fn(freq, id) {
    let numeric_id = result.unwrap(int.parse(id), 0)
    dict.upsert(freq, numeric_id, increment)
  })
}
