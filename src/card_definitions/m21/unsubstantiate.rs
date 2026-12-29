pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::SPELL,
            TargetRule::CREATURE,
        ])),
        &[Instruction::ReturnSpellToHand, Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};
