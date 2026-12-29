pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        one(TargetRule::PLAYER),
        &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    )],
    ..CardRules::EMPTY
};
