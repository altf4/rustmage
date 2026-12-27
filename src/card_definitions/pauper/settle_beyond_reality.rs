pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target creature you don't control.",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            }),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Exile target creature you control, then return it under its owner's control.",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            }),
            program: &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 1,
                    other: false,
                    nonland: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                    tapped: false,
                }),
                TargetSpec::one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                    tapped: false,
                }),
            ]),
            program: &[
                Instruction::Exile,
                Instruction::SelectGroup(1),
                Instruction::BlinkImmediately {
                    counter: None,
                    tapped: false,
                },
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
