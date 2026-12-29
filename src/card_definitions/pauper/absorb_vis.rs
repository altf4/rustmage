pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
            Instruction::gain_life(4),
        ],
    ),
    activated: &[ActivatedAbility::cycling_with(
        ManaCost::with_symbols(1, &[ChoiceColor::Black]),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
