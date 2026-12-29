pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::DESTROY],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 0,
            colored: [1, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
