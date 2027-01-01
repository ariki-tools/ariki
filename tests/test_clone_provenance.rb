# frozen_string_literal: true

require 'json'
require 'minitest/autorun'
require 'open3'
require 'tmpdir'
require_relative 'clone_provenance'

# Keep detector output separate from the evidence about how a match arose.
class CloneProvenanceTest < Minitest::Test
  BEFORE = <<~RUBY
    class Worker
      def execute
        begin
          process
          finish
        rescue => problem
          cancel
          record(reason: problem.message)
        end
      end
      private
    end
  RUBY

  AFTER = <<~RUBY
    class Worker
      def execute
        process
        finish
      rescue StandardError => err
        cancel
        record(reason: err.message)
      end
      private
    end
  RUBY

  def groups(dir)
    out, err, status = Open3.capture3('km', 'dups', '--show-all', '--format', 'json', chdir: dir)
    assert status.success?, err
    JSON.parse(out).fetch('metrics').fetch('duplicate_groups')
  end

  def test_detector_boundary
    Dir.mktmpdir do |dir|
      peer = AFTER.sub('Worker', 'Peer').sub('process', 'other_action')
      File.write(File.join(dir, 'peer.rb'), peer)
      counts = [BEFORE, AFTER].map do |source|
        File.write(File.join(dir, 'worker.rb'), source)
        groups(dir)
      end
      assert_equal [0, 1], counts
    end
  end

  def test_same_method
    [AFTER, AFTER.sub('finish', "# done\n    finish"), BEFORE].each do |source|
      assert_equal :same_method_shape, CloneProvenance.classify(BEFORE, source, 4)
    end
  end

  def test_uncertain_or_changed
    [
      AFTER.sub('Worker', 'Other'), AFTER.sub('execute', 'copy'),
      AFTER.sub('process', 'dispatch'), AFTER.sub('cancel', 'retry_later'),
      AFTER.sub('message', 'class'), AFTER.sub('StandardError', 'Exception'),
      AFTER.sub('cancel', "cancel\n    cancel"), AFTER.sub('cancel', 'items.each { cancel }'),
      AFTER.sub('finish', "finish\n    err = nil"), AFTER + AFTER, "#{AFTER}def"
    ].each do |source|
      assert_equal :unresolved, CloneProvenance.classify(BEFORE, source, 4), source
    end
  end

  def test_only_added_lines_inside_the_match
    assert_equal :same_method_shape, CloneProvenance.classify(BEFORE, AFTER, [4, 5, 6, 7])
    assert_equal :unresolved, CloneProvenance.classify(BEFORE, AFTER, [4, 9])
    assert_equal :unresolved, CloneProvenance.classify(BEFORE, AFTER, [])
    copied = AFTER + AFTER.sub('Worker', 'Other')
    assert_equal :unresolved, CloneProvenance.classify(BEFORE, copied, AFTER.lines.size + 4)
  end

  def test_parameter_capture
    old = BEFORE.sub('execute', 'execute(err)')
    current = AFTER.sub('execute', 'execute(err)')
    assert_equal :unresolved, CloneProvenance.classify(old, current, 4)
  end

  def test_missing_or_ambiguous_origin
    ['', 'def', BEFORE + BEFORE].each do |source|
      assert_equal :unresolved, CloneProvenance.classify(source, AFTER, 4)
    end
    assert_equal :unresolved, CloneProvenance.classify(BEFORE, AFTER, 9)
  end
end

# Observations refer to the original pair of synthetic methods.
class CloneObservationTest < Minitest::Test
  BEFORE = CloneProvenanceTest::BEFORE
  AFTER = CloneProvenanceTest::AFTER

  def test_observation_separates_syntax_from_constant_lookup
    expected = %i[same_method_shape outer_begin local_rename exception_lookup_unknown]
    assert_equal expected, CloneProvenance.observe(BEFORE, AFTER, 4)
    assert_equal expected, CloneProvenance.observe(AFTER, BEFORE, 4)
    implicit = AFTER.sub(' StandardError', '')
    assert_equal %i[same_method_shape outer_begin local_rename], CloneProvenance.observe(BEFORE, implicit, 4)
    assert_equal [:same_method_shape], CloneProvenance.observe(AFTER, AFTER, 4)
  end

  def test_a_partial_begin_cannot_explain_a_whole_method
    partial = BEFORE.sub('    begin', "    process\n    begin").sub("      process\n", '')
    assert_equal [:unresolved], CloneProvenance.observe(partial, AFTER, 4)
  end

  def test_owner_chain_is_part_of_identity
    old = "module Example\n#{BEFORE}end\n"
    current = "module Example\n#{AFTER}end\n"
    assert_equal :same_method_shape, CloneProvenance.classify(old, current, 5)
    assert_equal :unresolved, CloneProvenance.classify(old, current.sub('Example', 'Other'), 5)
    assert_equal :unresolved, CloneProvenance.classify(old, current.sub('module', 'class'), 5)
    assert_equal :unresolved, CloneProvenance.classify(old, current.sub('execute', 'self.execute'), 5)
  end

  def test_extra_handler_even_when_querying_the_original
    peer = AFTER.sub('Worker', 'Peer').sub('process', 'other_action')
    copy = peer.sub('Peer', 'Replica')
    assert_equal :same_method_shape, CloneProvenance.classify(BEFORE + peer, AFTER + peer, 4)
    expected = %i[unresolved unpaired_handler]
    assert_equal expected, CloneProvenance.observe(BEFORE + peer, AFTER + peer + copy, 4)
    assert_equal expected, CloneProvenance.observe(BEFORE + peer, AFTER + copy, 4)
  end

  def test_extra_method
    copy = AFTER.sub('execute', 'copy')
    assert_equal %i[unresolved unpaired_handler], CloneProvenance.observe(BEFORE, AFTER + copy, 4)
  end

  def test_overlapping_method_boundary
    joined = AFTER.sub("  end\n  private", "  end; def next_step; end\n  private")
    assert_equal [:unresolved], CloneProvenance.observe(BEFORE, joined, [4, 8])
    assert_equal [:unresolved], CloneProvenance.observe(BEFORE, joined, [8, 4])
  end

  def test_namespace_exception_handling
    %w[class module].product(%w[rescue ensure]).each do |type, clause|
      scoped = "#{type} Container\n#{AFTER}#{clause}\n  cleanup\nend\n"
      assert_equal [:unresolved], CloneProvenance.observe(scoped, scoped, 5)
    end
  end

  def test_wrapped_copy_cannot_hide_under_a_matching_original
    copy = AFTER.sub('def execute', 'private def copy')
    conditional = AFTER.sub('def execute', "if ready\n  def copy").sub('  private', '  end')
    [copy, conditional].each do |source|
      assert Prism.parse(source).success?
      assert_equal [:unresolved], CloneProvenance.observe(BEFORE, AFTER + source, 4)
      assert_equal [:unresolved], CloneProvenance.observe(BEFORE + source, AFTER, 4)
    end
  end

  def test_shared_boundary_with_an_unindexed_definition
    ['def self.next_step', 'private def next_step'].each do |extra|
      joined = AFTER.sub("  end\n  private", "  end; #{extra}; end\n  private")
      assert Prism.parse(joined).success?
      assert_equal [:unresolved], CloneProvenance.observe(BEFORE, joined, [4, 8])
    end
  end

  def test_visibility_on_a_queried_method_boundary
    leading = AFTER.sub('def execute', 'private; def execute')
    trailing = AFTER.sub("  end\n  private", '  end; private')
    assert_equal [:unresolved], CloneProvenance.observe(BEFORE, leading, [2, 4])
    assert_equal [:unresolved], CloneProvenance.observe(BEFORE, trailing, [4, 8])
    assert_equal :same_method_shape, CloneProvenance.classify(BEFORE, AFTER, [2, 8])
  end

  def test_bad_locations
    [nil, 0, -1, '4', 4..5, [4, nil], [4, 5.5]].each do |lines|
      assert_equal [:unresolved], CloneProvenance.observe(BEFORE, AFTER, lines)
    end
  end
end

# Byte ranges outside the method can affect its meaning even with an identical body.
class CloneContextTest < Minitest::Test
  SOURCE = CloneProvenanceTest::AFTER
  CHANGED = %i[same_method_shape context_changed].freeze

  def test_removing_visibility_after_the_method
    hidden = SOURCE.sub('  private', '  private :execute')
    visible = SOURCE.sub("  private\n", '')
    assert_equal CHANGED, CloneProvenance.observe(hidden, visible, 4)
  end

  def test_explicit_exception_name_in_both_versions
    shadowed = SOURCE.sub('class Worker', "class Worker\n  StandardError = ArgumentError")
    assert_equal CHANGED, CloneProvenance.observe(SOURCE, shadowed, 5)
  end

  def test_unrelated_edit_after_the_class
    assert_equal CHANGED, CloneProvenance.observe(SOURCE, "#{SOURCE}# notes\n", 4)
  end

  def test_only_local_normalization_with_multibyte_context
    prefix = "# café\n"
    before = prefix + CloneProvenanceTest::BEFORE
    after = prefix + SOURCE
    flags = %i[same_method_shape outer_begin local_rename exception_lookup_unknown]
    assert_equal flags, CloneProvenance.observe(before, after, 5)
    assert_equal flags + [:context_changed], CloneProvenance.observe(before, after.sub('é', 'e'), 5)
  end
end
