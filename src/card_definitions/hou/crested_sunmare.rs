pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Horse"),
                ..CreatureFilter::OTHER_YOURS
            },
            Keywords::INDESTRUCTIBLE,
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::LifeGainedThisTurn,
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::EACH_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(
            Card::from_catalogue_id(17362),
            1,
        )],
    }],
    ..CardRules::EMPTY
};
