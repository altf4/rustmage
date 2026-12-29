// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StartYourEngines],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::draw(1)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::ControllerSpeed, 4),
            event: &TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: None,
            },
        },
        &[Instruction::mill(PlayerSet::Opponent, 2)],
    )],
    ..CardRules::EMPTY
};
