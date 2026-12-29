pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
            .with_self_sacrifice(),
        &[Instruction::scry(2)],
    )],
    ..CardRules::EMPTY
};
