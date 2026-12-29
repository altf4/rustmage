pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[Instruction::FightSource],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 0, 1, 0],
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
