pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Tap, Instruction::scry(1), Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
