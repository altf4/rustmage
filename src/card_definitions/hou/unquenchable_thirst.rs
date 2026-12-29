const DESERT: StatValue = StatValue::Sum(&[
    StatValue::Count(CountFilter {
        subtype: Some("Desert"),
        ..CountFilter::controlled(0)
    }),
    StatValue::Count(CountFilter {
        subtype: Some("Desert"),
        ..CountFilter::in_your_graveyard(0)
    }),
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: DESERT,
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Tap(Subject::Attached)],
    }],
    ..CardRules::EMPTY
};
