pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 1)],
    )],
    ..CardRules::EMPTY
};
