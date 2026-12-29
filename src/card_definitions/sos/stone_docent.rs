pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            &[Instruction::gain_life(2), Instruction::surveil(1)],
        )
    }],
    ..CardRules::EMPTY
};
