pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice_remembering(
                SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                SacrificeValue::ManaValue,
                1,
            ),
            Instruction::SearchSacrificedManaValue {
                kinds: CREATURE_KIND,
                increment: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
