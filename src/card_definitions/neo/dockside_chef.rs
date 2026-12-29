pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(
                SacrificeFilter::ARTIFACT_OR_CREATURE,
            )),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
