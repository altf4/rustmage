pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Count(CountFilter {
                    subtype: Some("Treasure"),
                    ..CountFilter::controlled(0)
                }),
            ))],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
    ],
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    ..CardRules::EMPTY
};
