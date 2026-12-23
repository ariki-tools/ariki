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

def spans(node, path, result)
  name = owner(node)
  if name
    path += [[node.type, name]]
    loc = node.location
    result << [loc.start_line, loc.end_line, JSON.generate(path)]
  end
  node.compact_child_nodes.each { |child| spans(child, path, result) }
  result
end

parsed = Prism.parse($stdin.read)
exit 1 unless parsed.success?
puts JSON.generate(spans(parsed.value, [], []))
