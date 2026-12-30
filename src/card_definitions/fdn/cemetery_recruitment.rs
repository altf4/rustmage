// Directly authored from the paired pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::ReturnToHandDrawForSubtype("Zombie")],
    ),
    ..CardRules::EMPTY
};
