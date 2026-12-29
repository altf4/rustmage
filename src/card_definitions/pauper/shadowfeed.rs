pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::Exile, Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};
