pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::Any,
            kinds: 1,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
