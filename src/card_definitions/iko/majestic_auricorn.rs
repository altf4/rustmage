pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MUTATE.union(Keywords::VIGILANCE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost {
                generic: 3,
                colored: [1, 0, 0, 0, 0, 0],
            }],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
    }],
    ..CardRules::EMPTY
};
