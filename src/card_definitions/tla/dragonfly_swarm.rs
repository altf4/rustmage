const POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Count(CountFilter {
            exclude: 1 | 2,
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
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: LESSONS,
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::SelfDies,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(POWER)],
    }],
    ..CardRules::EMPTY
};
