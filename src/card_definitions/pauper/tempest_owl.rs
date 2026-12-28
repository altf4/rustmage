pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: TargetPlan::Single(TargetSpec {
            rule: object(0),
            min: 0,
            max: 3,
        }),
        program: &[Instruction::Tap],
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
