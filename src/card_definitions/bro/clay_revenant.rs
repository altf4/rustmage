pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
