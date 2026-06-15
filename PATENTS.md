# Hollomon3 Patent Pledge

**Effective Date:** June 15, 2026

## Covered Patents

This pledge applies to any patents or patent applications now or hereafter
owned or controlled by the contributors to the hollomon3 crate that cover
techniques implemented in this software, including but not limited to:

- Hilbert curve mapping for file content fingerprinting
- Lanczos-3 two-pass separable downsampling with fixed-point arithmetic
- AVX2-accelerated batch distance-to-coordinate conversion
- The cluster-ID fingerprint format (`<order_char>.<fingerprint_hex32>`)
- Content-based malware identification via Hilbert fingerprint databases
- Streaming fingerprint computation with thread-local buffer reuse

(collectively, the "Covered Patents").

## Pledge

The contributors to hollomon3 (the "Pledgors") pledge not to assert any
Covered Patents against any person or entity ("Covered Party") who:

**(a)** Independently implements the hollomon fingerprinting techniques
described in this crate for non-commercial purposes, including academic
research, open-source development, and personal use.

**(b)** Builds, distributes, or uses software under an OSI-approved open
source license or a source-available license that permits public
inspection of source code, provided such software is not offered as a
competing commercial service to any Pledgor's commercial offerings.

**(c)** Is an academic researcher or non-commercial research institution
using the Covered Patents for research, teaching, or publication.

**(d)** Is an individual developer or single team running self-hosted
internal deployments of fingerprinting systems not offered as a
third-party service. Multi-team or organization-wide deployments are
encouraged to contact the Pledgors regarding a commercial license.

All of the above apply regardless of whether such parties use hollomon3
software or independently implement the described techniques.

## Exclusions

This pledge does not extend to any Covered Party that offers a commercial
hosted service, SaaS platform, or distributed product that competes with
or replicates the core functionality of any Pledgor's commercial
fingerprinting or threat intelligence products. Commercial licensing
terms are available upon request.

## Defensive Termination

This pledge shall automatically terminate with respect to any Covered
Party that files, maintains, threatens, or voluntarily participates in
any patent infringement claim or proceeding against any Pledgor, their
affiliates, or any user or distributor of hollomon3 software. Upon such
termination, the Covered Party loses the benefit of this pledge, but
such termination shall not affect the rights of any other Covered Party.
A Pledgor may, at their sole discretion, restore coverage to a
terminated Covered Party upon dismissal or resolution of the claim.

## Transferability

The Pledgors intend this pledge to be binding upon any assignee or
successor in interest to the Covered Patents. Any transfer of Covered
Patents shall require the transferee to accept the terms of this pledge
in writing, or this pledge shall be recorded as an encumbrance on the
transferred patents.

## Irrevocability

Except as provided in the Defensive Termination section above, this
pledge is irrevocable.

## Disclaimer

This document constitutes a public pledge and statement of intent only.
It is not a license to use hollomon3 software (which is governed
separately by the MIT license included with this crate). This document
contains no representation or warranty regarding the validity,
enforceability, or scope of any Covered Patent, nor any representation
that any activity described herein would or would not infringe any
patent. This pledge does not create any legally binding obligation
unless and until accepted by a specific party in writing.
