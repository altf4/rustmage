pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell {
            controller: CastRelation::Any,
            kinds: 0,
            excluded: CREATURE_KIND,
        }),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
