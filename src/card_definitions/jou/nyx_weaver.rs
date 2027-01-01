pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::mill(PlayerSet::Controller, 2)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black, ChoiceColor::Green],
            ))
        },
        one(TargetRule::in_your_graveyard(0)),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
