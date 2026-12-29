pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT),
        &[Instruction::DESTROY, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
