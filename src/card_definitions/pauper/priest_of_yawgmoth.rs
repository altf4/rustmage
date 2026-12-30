pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::SacrificeManaValue(
            ChoiceColor::Black,
        ))],
    )],
    ..CardRules::EMPTY
};
