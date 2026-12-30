pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
            &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
        )
    }],
    ..CardRules::EMPTY
};
