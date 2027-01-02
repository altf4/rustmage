pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red; 2])),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesMonstrous,
        &[Instruction::sacrifice(
            PlayerSet::Each,
            SacrificeFilter::LAND,
            3,
        )],
    )],
    ..CardRules::EMPTY
};
