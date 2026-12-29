pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                tokens: Some(true),
                ..CreatureFilter::ANY
            }],
            stats: Stats {
                power: -1,
                toughness: 0,
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentTargetsController,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(
            CounterSubject::RelatedAbilityController,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
