pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::MUTATE.union(Keywords::DOUBLE_STRIKE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 2,
                    colored: [2, 0, 1, 0, 0, 0],
                },
                ManaCost {
                    generic: 2,
                    colored: [2, 0, 0, 1, 0, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::Damage(4),
            Instruction::GainLife(PlayerSet::Controller, 4),
        ],
    }],
    ..CardRules::EMPTY
};
