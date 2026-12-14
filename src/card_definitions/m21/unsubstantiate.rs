pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Spell,
            TargetRule::Creature,
        ])),
        &[Instruction::ReturnSpellToHand, Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};
