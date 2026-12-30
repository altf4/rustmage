pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black])),
        one(TargetRule::OPPONENT),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
