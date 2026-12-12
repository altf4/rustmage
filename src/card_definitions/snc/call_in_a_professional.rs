// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::PlayersCannotGainLifeThisTurn,
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::Damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
