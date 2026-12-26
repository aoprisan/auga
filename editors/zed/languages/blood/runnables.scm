; A run button on each test. Names holding shell characters get none, because the name ends up on
; a command line: use the "blood test this file" task for those.
((test_item
  name: (string . (string_content) @run @test_name .))
  (#match? @test_name "^[A-Za-z0-9 _.,:;()/+-]+$")
  (#set! tag blood-test))
