pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::TAP,
        &[Instruction::RequirePlayersAttacksThisTurn(PlayerSet::Each)],
    )],
    ..CardRules::EMPTY
};
