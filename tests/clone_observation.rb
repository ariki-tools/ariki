# frozen_string_literal: true

# Keep observations separate from the syntax supported by the matcher.
module CloneProvenance
  module_function

  # A matching handler needs its own predecessor at each destination.
  def extra_handler?(before, after, pattern)
    after.any? do |key, nodes|
      matches = nodes.select { |node| matches_handler?(pattern, node) }
      next false if matches.empty?

      prior = before[key]
      !nodes.one? || !prior&.one? || !matches_handler?(pattern, prior.first)
    end
  end

  def matches_handler?(pattern, node)
    body = rescue_body(node)
    body && same_tree?(pattern, handler(node, body))
  end

  def changes(left, right)
    flags = [:same_method_shape]
    flags << :outer_begin if left.begin_keyword_loc.nil? != right.begin_keyword_loc.nil?
    a = left.rescue_clause
    b = right.rescue_clause
    flags << :local_rename if a.reference.name != b.reference.name
    flags << :exception_lookup_unknown if implicit?(a) != implicit?(b)
    flags
  end

  def implicit?(clause)
    clause.exceptions.empty?
  end

  def pair(old, current, lines)
    owners = lines.map { |line| candidate(current, line) }.uniq
    return unless owners.size == 1

    key, nodes = owners.first
    return unless nodes

    prior = old[key]
    [prior.first, nodes.first] if prior&.one? && comparable?(prior.first, nodes.first)
  end

  def compare(old, current, lines)
    prior, node = pair(old, current, lines)
    return [:unresolved] unless prior

    right = rescue_body(node)
    return %i[unresolved unpaired_handler] if extra_handler?(old, current, handler(node, right))

    changes(rescue_body(prior), right)
  end

  def valid_lines?(lines)
    !lines.empty? && lines.all? { |line| line.is_a?(Integer) && line.positive? }
  end

  def observe(before, after, added_lines)
    lines = added_lines.is_a?(Array) ? added_lines : [added_lines]
    return [:unresolved] unless valid_lines?(lines)

    old = parse(before)
    current = parse(after)
    return [:unresolved] unless old && current

    compare(old, current, lines)
  end

  def classify(before, after, added_lines)
    observe(before, after, added_lines).first
  end
end
