pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
                CountFilter {
                    subtype: Some("Treasure"),
                    ..CountFilter::controlled(0)
                },
            )))],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5302), 1)],
        },
    ],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    ..CardRules::EMPTY
};
