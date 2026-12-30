pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::TAP
        },
        &[Instruction::ExileGraveyard(PlayerSet::Each)],
    )],
    ..CardRules::EMPTY
};
