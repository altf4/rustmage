pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Untap(Subject::Targets), Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
