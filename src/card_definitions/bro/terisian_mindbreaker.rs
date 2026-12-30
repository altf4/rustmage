pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Mill(
        PlayerSet::Opponent,
        MillAmount::HalfLibraryRoundedUp,
    )])],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Blue; 3],
    ))],
    ..CardRules::EMPTY
};
