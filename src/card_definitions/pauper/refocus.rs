pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Untap, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
