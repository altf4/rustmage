pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTargetsPlayer(CastRelation::Any)),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
