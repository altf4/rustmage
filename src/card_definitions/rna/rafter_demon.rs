// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost {
            colored: [0, 0, 1, 1, 0, 0],
            generic: 3,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfSpectacleEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
