pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::create_tokens(Card(5295), 2)],
    )],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
                source_only: true,
                filter: CastFilter::Any,
                amount: SpellReductionAmount::Stat {
                    value: StatValue::Count(CountFilter {
                        subtype: Some("Sliver"),
                        ..CountFilter::controlled(0)
                    }),
                    factor: 1,
                },
                turn: CostTurn::Any,
                guard: StepGuard::Always,
            })],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Sliver"),
                Keywords::HASTE.union(Keywords::DOUBLE_STRIKE),
            ))],
        },
    ],
    ..CardRules::EMPTY
};
