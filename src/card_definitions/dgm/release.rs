pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice_distinct_types(
            PlayerSet::Each,
            ARTIFACT_KIND | CREATURE_KIND | ENCHANTMENT_KIND | LAND_KIND | PLANESWALKER_KIND,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19984)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
