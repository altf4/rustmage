const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: false,
    unless: Some(StepGuard::at_least(
        StatValue::ControlledCreaturePowerAtLeast {
            minimum: 4,
            other: false,
        },
        1,
    )),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(RESTRICTION)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoSpellsCastLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
