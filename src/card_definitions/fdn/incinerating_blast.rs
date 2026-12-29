pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage(6), Instruction::discard_up_to_draw(1)],
    ),
    ..CardRules::EMPTY
};
