#### Edit H1: `crates/mr-cli/src/create.rs` (replace)

````
    /// The heir's default scan horizon in years (11 … 31; 10 is the default,
````

````
    /// The heir's default scan horizon in years (11 … 63; 10 is the default,
````

#### Edit H2: `crates/mr-cli/src/upgrade.rs` (replace)

````
    /// The heir's default scan horizon in years (11 … 31; 10 is the default,
````

````
    /// The heir's default scan horizon in years (11 … 63; 10 is the default,
````

#### Edit H3: `crates/mr-codec/src/app/create.rs` (replace)

````
            Some(y) if y > 31 => {
                return Err(Failure::fail(format!(
                    "`--horizon {y}`: the horizon field holds 11 … 31 years (§3)"
````

````
            Some(y) if y > 63 => {
                return Err(Failure::fail(format!(
                    "`--horizon {y}`: the horizon field holds 11 … 63 years (§3)"
````

#### Edit H4: `crates/mr-codec/src/app/request.rs` (replace)

````
    /// The heir's default scan horizon in years (11 … 31; 10 is the default,
````

````
    /// The heir's default scan horizon in years (11 … 63; 10 is the default,
````

#### Edit H5: `crates/mr-codec/src/corpus_m4.rs` (replace)

````
    // *Shapes*): version, the 8 card flags, the horizon and floor flag,
````

````
    // *Shapes*): version, the 8 card flags, the horizon (5 low bits, then
    // its high bit),
````

#### Edit H6: `crates/mr-codec/src/corpus_m4.rs` (replace)

````
    let mut floor = B::start(V, &[HORIZON, SEAT_LETTER]);
    floor
        .push(20, header::HORIZON_BITS)
````

````
    // W-14 stage 1 (spec §3 *Horizon*): the bit after the 5 low bits is the
    // horizon's high bit, so 20 then 1 is a valid horizon of 52 (before it,
    // fold I's floor-flag vector).
    let mut horizon52 = B::start(V, &[HORIZON, SEAT_LETTER]);
    horizon52
        .push(20, header::HORIZON_BITS)
        .push(1, 1)
        .shape(&[PRESET])
        .u1_s1_preset0();
    let mut horizon42 = B::start(V, &[HORIZON, SEAT_LETTER]);
    horizon42
        .push(10, header::HORIZON_BITS)
        .push(1, 1)
        .shape(&[PRESET])
        .u1_s1_preset0();
    let mut horizon63 = B::start(V, &[HORIZON, SEAT_LETTER]);
    horizon63
        .push(31, header::HORIZON_BITS)
````

#### Edit H7: `crates/mr-codec/src/corpus_m4.rs` (replace)

````
            "m4_hdr_vec_floor_flag_refused",
            &["m4_hdr_reserved_floor_flag"],
            "a v1 card with a horizon and the floor flag set",
            floor,
````

````
            "m4_hdr_vec_horizon_52_high_bit",
            &["m4_hdr_reserved_floor_flag", "w14s1_hdr_horizon_vectors"],
            "a horizon of 52: 5 low bits 20, then the high bit 1 (W-14 stage 1; before it, the floor-flag vector, refused)",
            horizon52,
        ),
        raw(
            "m4_hdr_vec_horizon_42_high_bit",
            &["w14s1_hdr_horizon_vectors"],
            "a horizon of 42: 5 low bits 10, then the high bit 1 (W-14 stage 1)",
            horizon42,
        ),
        raw(
            "m4_hdr_vec_horizon_63",
            &["w14s1_hdr_horizon_vectors"],
            "a horizon of 63: 5 low bits 31, then the high bit 1 (W-14 stage 1)",
            horizon63,
````

#### Edit H8: `crates/mr-codec/src/error.rs` (replace)

````
    /// The reserved floor flag is set on a v1 card (spec §3 "Reserved flags
    /// (D)"; fold J, slice J1 defines the successor and addendum flags, so
    /// only the floor flag stays reserved). The displayed text is exactly
    /// the spec's pinned text; the field names the flag (`"floor"`, the bit
    /// after the horizon) and is not displayed.
````

````
    /// A reserved flag set on a v1 card (spec §3 "Reserved flags (D)"). Fold
    /// J, slice J1 defines the successor and addendum flags, and W-14 stage 1
    /// spends fold I's floor flag as the horizon's high bit, so no decode
    /// returns it; it stays for the tests that name it. The displayed text is
    /// exactly the spec's pinned text; the field names the flag and is not
    /// displayed.
````

#### Edit H9: `crates/mr-codec/src/error.rs` (replace)

````
    /// A horizon of 0 … 10 (spec §3: "a value of 0 … 10 is refused (absent
    /// means 10, so a present value must raise it)").
    #[error("a horizon of {0} years is refused: absent means 10, so a written horizon is 11 to 31")]
````

````
    /// A horizon of 0 … 10 (spec §3 *Horizon*: "a value of 0 … 10 is refused,
    /// once both parts are read").
    #[error("a horizon of {0} years is refused: absent means 10, so a written horizon is 11 to 63")]
````

#### Edit H10: `crates/mr-codec/src/header.rs` (replace)

````
//! ([`card_flag`]), the horizon and its floor flag, K − 1 and S_total − 1
````

````
//! ([`card_flag`]), the horizon (its 5 low bits, then its high bit), K − 1 and S_total − 1
````

#### Edit H11: `crates/mr-codec/src/header.rs` (replace)

````
    /// The horizon field (and its reserved floor flag) present.
````

````
    /// The horizon field (its 5 low bits and its high bit) present.
````

#### Edit H12: `crates/mr-codec/src/header.rs` (replace)

````
/// Width of the horizon field (spec §3: "5 bits, whole years, 11 … 31").
````

````
/// Width of the horizon field's low part (spec §3 *Horizon*: "its 5 low bits
/// are written first, as before, then its high bit"; W-14 stage 1): the
/// field is these 5 bits and one high bit, whole years, 11 … 63.
````

#### Edit H13: `crates/mr-codec/src/header.rs` (replace)

````
/// The reserved floor flag is not represented: it is 0 on every card this
/// version reads or writes. The successor and addendum flags are
/// [`Header::link`] (fold J, slice J1, spec §5d).
````

````
/// The horizon's high bit (W-14 stage 1, in the place of fold I's reserved
/// floor flag) is part of [`Header::horizon`]. The successor and addendum
/// flags are [`Header::link`] (fold J, slice J1, spec §5d).
````

#### Edit H14: `crates/mr-codec/src/header.rs` (replace)

````
    /// The horizon in whole years (11 … 31), when flagged.
````

````
    /// The horizon in whole years (11 … 63), when flagged.
````

#### Edit H15: `crates/mr-codec/src/header.rs` (replace)

````
            if y >= 1 << HORIZON_BITS {
                return bad(format!("horizon {y} does not fit {HORIZON_BITS} bits"));
            }
            w.write_bits(u64::from(y), HORIZON_BITS);
            w.write_bits(0, 1); // the reserved floor flag
````

````
            if y > 63 {
                return bad(format!("horizon {y} does not fit 6 bits"));
            }
            // Spec §3 *Horizon* (W-14 stage 1): the 5 low bits, then the
            // high bit.
            w.write_bits(u64::from(y & 31), HORIZON_BITS);
            w.write_bits(u64::from(y >> 5), 1);
````

#### Edit H16: `crates/mr-codec/src/header.rs` (replace)

````
/// own-wallet flag cleared"); their fields (the horizon and floor flag, m
````

````
/// own-wallet flag cleared"); their fields (the horizon with its high bit, m
````

#### Edit H17: `crates/mr-codec/src/header.rs` (replace)

````
        let y = read(r, HORIZON_BITS, "horizon")? as u8;
        if y < HORIZON_MIN {
            return Err(Error::HorizonTooSmall(y));
        }
        if read_bit(r, "floor flag")? {
            return Err(Error::ReservedFlag("floor"));
````

````
        // Spec §3 *Horizon* (W-14 stage 1): the 5 low bits, then the high
        // bit, both read as the horizon field; the value is the 5 bits plus
        // 32 × the high bit, refused below 11 once both parts are read.
        let low = read(r, HORIZON_BITS, "horizon")? as u8;
        let high = read_bit(r, "horizon")?;
        let y = low + if high { 32 } else { 0 };
        if y < HORIZON_MIN {
            return Err(Error::HorizonTooSmall(y));
````

#### Edit H18: `crates/mr-codec/src/identity.rs` (replace)

````
//!   field (with its reserved floor flag), m, the seat map, the bundle list
````

````
//!   field (with its high bit), m, the seat map, the bundle list
````

#### Edit H19: `scripts/api-stub/lib_stub.rs` (replace)

````
            /// The heir's default scan horizon in years (11 … 31; 10 is the default,
````

````
            /// The heir's default scan horizon in years (11 … 63; 10 is the default,
````

