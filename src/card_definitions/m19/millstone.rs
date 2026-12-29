pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(2)),
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 2)],
    )],
    ..CardRules::EMPTY
};
