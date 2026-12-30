pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
        &[Instruction::PutHandPermanentHasteSacrifice(
            SearchFilter::Artifact,
        )],
    )],
    ..CardRules::EMPTY
};
