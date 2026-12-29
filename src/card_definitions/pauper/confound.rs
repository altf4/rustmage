pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::Any,
            kinds: 1,
        }),
        &[Instruction::Counter, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
