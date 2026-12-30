pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::prevent_blocking(Subject::Targets)],
        )
    }],
    keywords: Keywords::CANT_BLOCK,
    ..CardRules::EMPTY
};
