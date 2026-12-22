;; Has a start function and already exports the name frot would give it.
(module
  (func $main)
  (export "\00start" (func $main))
  (start $main))
