pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::return_controlled(
            SacrificeFilter {
                kinds: ENCHANTMENT_KIND,
                ..SacrificeFilter::ANY
            },
            None,
        )],
    )],
    ..CardRules::EMPTY
};
