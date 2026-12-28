const OWN_SMALL_PERMANENT: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 0,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: 3,
    },
    predicate: &TargetPredicate::Permanent,
};
const fn colors(number: u8) -> TargetRule {
    match number {
        2 => TargetRule::Filtered {
            base: &OWN_SMALL_PERMANENT,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(2)),
        },
        3 => TargetRule::Filtered {
            base: &OWN_SMALL_PERMANENT,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(3)),
        },
        4 => TargetRule::Filtered {
            base: &OWN_SMALL_PERMANENT,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(4)),
        },
        _ => TargetRule::Filtered {
            base: &OWN_SMALL_PERMANENT,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(5)),
        },
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a multicolored permanent card tapped",
            targets: one(TargetRule::Union(&[
                colors(2),
                colors(3),
                colors(4),
                colors(5),
            ])),
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER.tapped())],
        },
        SpellMode {
            text: "Counter an instant or sorcery spell",
            targets: one(TargetRule::SpellKinds {
                kinds: 4 | 8,
                excluded: 0,
            }),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Destroy a creature or planeswalker with mana value 3 or less",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: 3,
            }),
            program: &[Instruction::Destroy],
        },
    ]),
    ..CardRules::EMPTY
};
