pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_CREATURES,
        1,
        0,
    )])],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};
