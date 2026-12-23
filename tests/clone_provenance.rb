# frozen_string_literal: true

# Offline experiment only. Never load the project or use this as a gate.
require 'prism'

# Compare lexical owners and method shapes without evaluating source.
module CloneProvenance
  module_function

  def methods_in(body, scope = [], found = {})
    Array(body&.body).each do |node|
      case node
      when Prism::ClassNode, Prism::ModuleNode
        methods_in(node.body, scope + [[node.type, node.constant_path.slice]], found)
      when Prism::DefNode
        next if node.receiver

        (found[scope + [node.name]] ||= []) << node
      end
    end
    found
  end

  def parse(source)
    result = Prism.parse(source)
    methods_in(result.value.statements) if result.success?
  end

  def candidate(source, line)
    matches = parse(source)&.select do |_, nodes|
      nodes.one? && (nodes.first.location.start_line..nodes.first.location.end_line).cover?(line)
    end
    matches.first if matches&.one?
  end

  def unwrap(body)
    return body unless body.is_a?(Prism::StatementsNode)

    body.body.first if body.body.one?
  end

  def rescue_body(method)
    body = unwrap(method.body)
    return unless body.is_a?(Prism::BeginNode) && !body.else_clause && !body.ensure_clause

    body if body.statements && supported?(body.rescue_clause)
  end

  def supported?(clause)
    return false unless clause&.statements && !clause.subsequent
    return false unless clause.reference.is_a?(Prism::LocalVariableTargetNode)

    clause.exceptions.empty? || clause.exceptions.map(&:slice) == ['StandardError']
  end

  # Only rename reads bound to the rescue target in a flat handler.
  class Rename < Prism::MutationCompiler
    def initialize(from, to)
      super()
      @from = from
      @to = to
    end

    def visit_local_variable_read_node(node)
      node.name == @from ? node.copy(name: @to) : node
    end
  end

  def mentions?(tree, name)
    tree&.breadth_first_search { |n| n.respond_to?(:name) && n.name == name }
  end

  def handler(method, body)
    clause = body.rescue_clause
    name = clause.reference.name
    return if method.locals.include?(:__probe_exception__)
    return if mentions?(method.parameters, name)
    return if mentions?(body.statements, name)
    return if unsupported_node(clause.statements)

    Rename.new(name, :__probe_exception__).visit(clause.statements)
  end

  def unsupported_node(statements)
    statements.breadth_first_search do |n|
      !%i[statements_node call_node arguments_node hash_node assoc_node symbol_node
          keyword_hash_node local_variable_read_node].include?(n.type)
    end
  end

  # Prism implements structural matching through Ruby case patterns.
  def same_tree?(pattern, tree)
    case tree
    when pattern then true
    else false
    end
  end

  def comparable?(old, current)
    return false unless same_tree?(old.parameters, current.parameters)

    left = rescue_body(old)
    right = rescue_body(current)
    return false unless left && right && same_tree?(left.statements, right.statements)

    normalized = handler(old, left)
    normalized && same_tree?(normalized, handler(current, right))
  end

  def origin(before, key)
    nodes = parse(before)&.fetch(key, nil)
    nodes.first if nodes&.one?
  end

  def classify(before, after, added_lines)
    lines = Array(added_lines)
    return :unresolved if lines.empty?

    key, nodes = candidate(after, lines.min)
    return :unresolved unless nodes
    return :unresolved if lines.max > nodes.first.location.end_line

    previous = origin(before, key)
    return :unresolved unless previous

    comparable?(previous, nodes.first) ? :same_method_shape : :unresolved
  end
end
