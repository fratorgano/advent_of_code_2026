import gleam/list
import gleam/string
import simplifile

pub fn read_input(day) -> List(String) {
  let assert Ok(contents) = simplifile.read(from: "../inputs/" <> day <> ".txt")
  split_input(contents)
}

pub fn split_input(strings) -> List(String) {
  list.filter(string.split(strings, "\n"), fn(s) { string.length(s) > 0 })
}
