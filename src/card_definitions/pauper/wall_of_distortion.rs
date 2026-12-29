pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            one(TargetRule::PLAYER),
            &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
