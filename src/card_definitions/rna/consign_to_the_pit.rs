// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Destroy, Instruction::DamageTargetController(2)],
    ),

    ..CardRules::EMPTY
};
