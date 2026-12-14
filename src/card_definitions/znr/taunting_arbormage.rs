pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::Creature),
        program: &[Instruction::RequireAllBlockersForTargets { group: 0 }],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 3,
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
