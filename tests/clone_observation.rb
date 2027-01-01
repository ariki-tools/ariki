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

  # The detector reports whole lines, including any text outside the method.
  def isolated_boundaries?(location, lines)
    return false if lines.include?(location.start_line) && !location.start_line_slice.strip.empty?
    return true unless lines.include?(location.end_line)

    last = location.source_lines.fetch(location.end_line - 1)
    last.byteslice(location.end_column..).strip.empty?
  end

  def owner(current, lines)
    owners = lines.map { |line| candidate(current, line) }.uniq
    return unless owners.size == 1

    key, nodes = owners.first
    [key, nodes.first] if nodes && isolated_boundaries?(nodes.first.location, lines)
  end

  def pair(old, current, lines)
    key, node = owner(current, lines)
    prior = old[key]
    [prior.first, node] if prior&.one? && comparable?(prior.first, node)
  end

  def context(source, method)
    location = method.location
    [source.byteslice(0...location.start_offset).b, source.byteslice(location.end_offset..).b]
  end

  def compare(old, current, lines, before, after)
    prior, node = pair(old, current, lines)
    return [:unresolved] unless prior

    right = rescue_body(node)
    return %i[unresolved unpaired_handler] if extra_handler?(old, current, handler(node, right))

    flags = changes(rescue_body(prior), right)
    flags << :context_changed unless context(before, prior) == context(after, node)
    flags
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

    compare(old, current, lines, before, after)
  end

  def classify(before, after, added_lines)
    observe(before, after, added_lines).first
  end
end
