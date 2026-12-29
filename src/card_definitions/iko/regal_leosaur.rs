pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 1,
                    colored: [0, 0, 0, 2, 0, 0],
                },
                ManaCost {
                    generic: 1,
                    colored: [1, 0, 0, 1, 0, 0],
                },
                ManaCost {
                    generic: 1,
                    colored: [2, 0, 0, 0, 0, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            2,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
