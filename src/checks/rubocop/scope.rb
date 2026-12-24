# frozen_string_literal: true

# Parse stdin as data. Return lexical declaration spans, never method bodies.
require 'json'
require 'prism'

def owner(node)
  case node
  when Prism::ClassNode, Prism::ModuleNode then node.constant_path.slice
  when Prism::SingletonClassNode then node.expression.slice
  when Prism::DefNode then [node.receiver&.slice, node.name]
  end
end

def span(loc, path)
  start = [loc.start_line, loc.start_character_column + 1]
  finish = [loc.end_line, loc.end_character_column]
  [start, finish, JSON.generate(path)]
end

def spans(node, path, result, counts)
  name = owner(node)
  if name
    key = [path, node.type, name]
    counts[key] += 1
    path += [[node.type, name, counts[key]]]
    result << span(node.location, path)
  end
  node.compact_child_nodes.each { |child| spans(child, path, result, counts) }
  result
end

parsed = Prism.parse($stdin.read)
exit 1 unless parsed.success?
puts JSON.generate(spans(parsed.value, [], [], Hash.new(0)))
