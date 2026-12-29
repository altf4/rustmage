const POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Count(CountFilter {
            exclude: CREATURE_KIND | LAND_KIND,
            ..CountFilter::in_your_graveyard(0)
        }),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};

const LESSONS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Lesson"),
    ..CountFilter::in_your_graveyard(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(LESSONS, 1),
                event: &TriggerCondition::SelfDies,
            },
            &[Instruction::draw(1)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(POWER)],
    }],
    ..CardRules::EMPTY
};
