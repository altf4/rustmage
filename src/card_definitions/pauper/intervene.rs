pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::Any,
            kinds: CREATURE_KIND,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
