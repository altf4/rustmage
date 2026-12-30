pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 5)],
    ),
    activated: &[ActivatedAbility::cycling(ManaCost::BLUE)],
    ..CardRules::EMPTY
};
