pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[Instruction::CreaturePowerDamageAny {
            source: 0,
            recipient: 1,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11401)),
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 1, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 2, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
