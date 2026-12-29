pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::PLAYER),
        &[Instruction::LookTargetHand],
    )],
    ..CardRules::EMPTY
};
