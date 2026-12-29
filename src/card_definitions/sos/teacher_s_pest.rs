pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::attacks(&[Instruction::gain_life(1)])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black, ChoiceColor::Green],
            )),
            &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
        )
    }],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
