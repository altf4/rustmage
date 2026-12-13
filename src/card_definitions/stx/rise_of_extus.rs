pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 4 | 8,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::Exile,
            Instruction::SelectGroup(1),
            Instruction::Exile,
            Instruction::Learn,
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 4,
                colored: [1, 0, 1, 0, 0, 0],
            },
            ManaCost {
                generic: 4,
                colored: [2, 0, 0, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
