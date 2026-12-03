#!/usr/bin/env ruby
# frozen_string_literal: true

require_relative 'indexnow'

def check(actual, expected)
  return if actual == expected

  warn "expected #{expected.inspect}, got #{actual.inspect}"
  exit 1
end

check(
  IndexNow.site_root([
    'https://kaptanoguz.github.io/Kuzgun/',
    'https://kaptanoguz.github.io/Kuzgun/using-kuzgun/'
  ]),
  'https://kaptanoguz.github.io/Kuzgun'
)

check(
  IndexNow.site_root([
    'https://example.com/guide/',
    'https://example.com/download/'
  ]),
  'https://example.com'
)

check(
  IndexNow.site_root(['https://example.com/only.html']),
  'https://example.com'
)

check(
  IndexNow.sitemap_url_of('host' => 'example.com'),
  'https://example.com/sitemap.xml'
)

puts 'indexnow_test: ok'
