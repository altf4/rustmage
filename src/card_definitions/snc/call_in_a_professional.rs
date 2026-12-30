// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::ProhibitLifeGainThisTurn(PlayerSet::Each),
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
