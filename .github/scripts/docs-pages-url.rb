#!/usr/bin/env ruby
# frozen_string_literal: true

# The stable docs are built from the newest release tag. That tag's
# _config.yml still names the GitHub repository as the site, so its sitemap
# points at github.com. GitHub Pages serves the site at kaptanoguz.github.io.
# Rewrite only the top-level `url:` before Jekyll runs.

PAGES_URL = 'https://kaptanoguz.github.io'

source = ENV.fetch('VITEPRESS_VERSION_SOURCE')
path = File.join(source, '_config.yml')
text = File.read(path)
updated = text.sub(/^url:\s+\S+/, "url: #{PAGES_URL}")
warn "docs-pages-url: no top-level url in #{path}" if updated == text && !text.match?(/^url:\s+#{Regexp.escape(PAGES_URL)}\s*$/)
File.write(path, updated) if updated != text
