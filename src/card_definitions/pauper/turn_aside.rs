pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::You,
            kinds: 0,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
