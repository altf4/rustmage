// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell {
            controller: CastRelation::Any,
            kinds: 0,
            excluded: CREATURE_KIND,
        }),
        &[Instruction::Counter, Instruction::UntapLands(3)],
    ),
    ..CardRules::EMPTY
};
