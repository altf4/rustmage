pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::AttachedControllerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::Active,
            AmountValue::Fixed(2),
        )],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(-2, -2)],
    }],

    ..CardRules::EMPTY
};
