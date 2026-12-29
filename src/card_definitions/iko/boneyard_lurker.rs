pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 2,
                    colored: [0, 0, 2, 0, 0, 0],
                },
                ManaCost {
                    generic: 2,
                    colored: [0, 0, 1, 0, 1, 0],
                },
                ManaCost {
                    generic: 2,
                    colored: [0, 0, 0, 0, 2, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
