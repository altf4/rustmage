// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(6)),
        &[Instruction::RequirePlayersAttacksThisTurn(
            PlayerSet::Opponent,
        )],
    )],
    ..CardRules::EMPTY
};
