pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            2,
        ))],
    )],
    ..CardRules::EMPTY
};
