pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::Creature),
        program: &[Instruction::Destroy],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 1, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
