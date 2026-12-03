#!/usr/bin/env ruby
# frozen_string_literal: true

require 'open3'
require 'tmpdir'

script = File.expand_path('docs-pages-url.rb', __dir__)
Dir.mktmpdir do |dir|
  config = File.join(dir, '_config.yml')
  File.write(config, <<~YAML)
    title: Kuzgun
    url: https://github.com/kaptanoguz/Kuzgun
    baseurl: ""
    publisher:
      url: https://github.com/kaptanoguz
  YAML
  _out, status = Open3.capture2e({ 'VITEPRESS_VERSION_SOURCE' => dir }, 'ruby', script)
  abort 'docs-pages-url failed' unless status.success?

  text = File.read(config)
  abort text unless text.include?("url: https://kaptanoguz.github.io\n")
  abort text unless text.include?('url: https://github.com/kaptanoguz')
end

puts 'docs-pages-url_test: ok'
