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
        fragments: &[
            StaticAbilityFragment::ATTACHED_CANT_ATTACK_OR_BLOCK,
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(DESERT, 1),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
