pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
        },
        one(TargetRule::OPPONENT),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::SacrificedToughness,
        )],
    )],
    ..CardRules::EMPTY
};
