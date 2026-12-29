pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::sacrifice(
            PlayerSet::Targeted,
            SacrificeFilter::CREATURE,
            1,
        )],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
