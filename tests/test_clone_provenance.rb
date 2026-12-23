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
