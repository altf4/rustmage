pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[Instruction::FightSource],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Green])),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
