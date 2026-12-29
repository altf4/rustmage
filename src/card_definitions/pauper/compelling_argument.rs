pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 5)],
    ),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
