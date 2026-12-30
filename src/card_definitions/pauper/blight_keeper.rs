pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(7, &[ChoiceColor::Black]))
            .with_self_sacrifice(),
        one(TargetRule::OPPONENT),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
            Instruction::gain_life(4),
        ],
    )],
    ..CardRules::EMPTY
};
