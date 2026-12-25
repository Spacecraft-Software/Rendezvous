;;; SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
;;; SPDX-License-Identifier: GPL-3.0-or-later
;;;
;;; GNU Guix package definition for Rendezvous (Standard §5.5). The version
;;; and the source hash are written by tools/release.sh at the release and
;;; checked against the tag by `release.sh verify` (CI:
;;; .github/workflows/release.yml); never edit them by hand. The source is the
;;; deterministic release tarball, a release asset of the signed tag (§25.3).
;;; The Info manual is installed to share/info; Guix profiles build the Info
;;; directory themselves, which is install-info's job here (§8.6).
;;;
;;; Build:  guix build -f packaging/guix.scm

(use-modules (guix packages)
             (guix download)
             (guix gexp)
             (guix build-system cargo)
             ((guix licenses) #:prefix license:)
             (gnu packages texinfo)
             (gnu packages video))

;; The locked crates.io sources (rendezvous-cargo-inputs), generated from
;; Cargo.lock by `sh tools/release.sh guix-crates`. cargo-build-system builds
;; offline, so without these the build cannot resolve a crate.
(include "guix-crates.scm")

(define-public rendezvous
  (package
    (name "rendezvous")
    (version "0.2.0")                     ; tools/release.sh
    (source
     (origin
       (method url-fetch)
       (uri (string-append "https://github.com/Spacecraft-Software/Rendezvous/releases/download/v"
                           version "/rendezvous-" version ".tar.gz"))
       (sha256 (base32 "0dnrib17lj66bj558lila8k0glg39hdi4qa054yr7bmx30a78dpd")))) ; tools/release.sh
    (build-system cargo-build-system)
    (arguments
     (list #:install-source? #f
           #:phases
           #~(modify-phases %standard-phases
               ;; The integration tests start a real, headless mpv; a missing
               ;; mpv must fail them, never skip them.
               (add-before 'check 'require-mpv
                 (lambda _ (setenv "RENDEZVOUS_REQUIRE_MPV" "1")))
               (add-after 'install 'install-extras
                 (lambda* (#:key outputs #:allow-other-keys)
                   (let* ((out (assoc-ref outputs "out"))
                          (info (string-append out "/share/info"))
                          (apps (string-append out "/share/applications"))
                          (doc (string-append out "/share/doc/rendezvous")))
                     (mkdir-p info)
                     (invoke "makeinfo" "--no-split" "doc/rendezvous.texi"
                             "-o" (string-append info "/rendezvous.info"))
                     (install-file "data/rendezvous.desktop" apps)
                     (install-file "SKILL.md" doc)
                     ;; Shell completions, generated from the CLI by a test.
                     (for-each
                      (lambda (pair)
                        (let ((dest (string-append out "/share/" (cdr pair))))
                          (mkdir-p (dirname dest))
                          (copy-file (string-append "data/completions/" (car pair))
                                     dest)))
                      '(("rendezvous.bash" . "bash-completion/completions/rendezvous")
                        ("_rendezvous" . "zsh/site-functions/_rendezvous")
                        ("rendezvous.fish" . "fish/vendor_completions.d/rendezvous.fish")
                        ("rendezvous.nu" . "nushell/vendor/autoload/rendezvous.nu")
                        ("_rendezvous.ps1" . "rendezvous/completions/_rendezvous.ps1")
                        ("rendezvous.elv" . "rendezvous/completions/rendezvous.elv")))))))))
    (inputs rendezvous-cargo-inputs)
    (native-inputs (list mpv texinfo))
    (propagated-inputs (list mpv))
    (home-page "https://Rendezvous.SpacecraftSoftware.org/")
    (synopsis "Join the running mpv or launch one")
    (description
     "Rendezvous gives mpv single-instance behaviour: the first call starts a
player and later calls add their files to its playlist.  It shares the socket
of mpv's own @command{umpv}, so both tools feed one player.")
    (license license:gpl3+)))

rendezvous
