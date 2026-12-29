pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            &[Instruction::RETURN_TO_HAND],
        )
    }],
    keywords: Keywords::NO_GREATER_POWER_BLOCKERS,
    ..CardRules::EMPTY
};
