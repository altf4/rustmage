pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP.with_self_sacrifice(),
        one(TargetRule::PLAYER),
        &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    )],
    ..CardRules::EMPTY
};
