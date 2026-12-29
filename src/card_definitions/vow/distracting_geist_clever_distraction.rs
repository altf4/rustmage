pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 4,
            colored: [1, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
