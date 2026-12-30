pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter {
                kinds: CREATURE_KIND | LAND_KIND,
                other: true,
                ..SacrificeFilter::ANY
            },
            1,
        )],
    )],
    ..CardRules::EMPTY
};
