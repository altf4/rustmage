pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MUTATE.union(Keywords::REACH),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost {
                generic: 3,
                colored: [0, 0, 0, 1, 0, 0],
            }],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::NONE,
        program: &[Instruction::discard_up_to_draw(1)],
    }],
    ..CardRules::EMPTY
};
