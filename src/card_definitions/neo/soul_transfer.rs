pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature or planeswalker",
            targets: one(object(1 | 64)),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Return a creature or planeswalker card",
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1 | 64,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Exile and return",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(object(1 | 64)),
                TargetSpec::one(TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1 | 64,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
            ]),
            program: &[
                Instruction::Exile,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    extras: &CardExtras {
        cast_mode_requirements: &[(2, StatValue::ControlsEachPermanentType(16 | 32))],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
