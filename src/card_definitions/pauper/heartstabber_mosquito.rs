pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::DESTROY],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
