pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Green],
                ))],
                1,
            ),
            Instruction::Skip(1),
            Instruction::SacrificeSource,
        ],
    )],
    ..CardRules::EMPTY
};
