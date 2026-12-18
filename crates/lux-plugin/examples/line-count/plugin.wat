(component
  (import "lux:editor/document@1.0.0" (instance $doc
    (export "line-count" (func (result u32)))))
  (alias export $doc "line-count" (func $count))
  (core func $lower (canon lower (func $count)))
  (core module $module
    (import "editor" "count" (func $get (result i32)))
    (func (export "run") (result i32) (call $get)))
  (core instance $inst (instantiate $module
    (with "editor" (instance (export "count" (func $lower))))))
  (func (export "run") (result u32) (canon lift (core func $inst "run"))))
