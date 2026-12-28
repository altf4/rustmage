// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::damage(1),
            Instruction::PreventTargetsBlockingThisTurn,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
