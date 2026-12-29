pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
