pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::OtherCreaturesFood(0)],
    }],
    activated: &[ActivatedAbility::FOOD],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterRelatedUnlessSacrifice {
                filter: SacrificeFilter::FOOD,
                amount: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Food"],
                ..DepartureRule::DIES
            }),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
