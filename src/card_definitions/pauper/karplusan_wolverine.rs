pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlocked,
        targets: one(TargetRule::Any),
        program: &[Instruction::May { skip: 1 }, Instruction::Damage(1)],
    }],
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
