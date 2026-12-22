;; Five million slots: 80 MB at 16 bytes each, past the 64 MiB cap.
(module (table 5000000 funcref))
