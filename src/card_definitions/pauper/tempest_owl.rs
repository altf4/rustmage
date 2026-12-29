pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: TargetPlan::up_to(3, TargetRule::PERMANENT),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 4,
            colored: [0, 1, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
