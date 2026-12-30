pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::OTHER_YOURS.with_subtype("Horse"),
            Keywords::INDESTRUCTIBLE,
        ))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 1),
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::create_tokens(
            Card::from_catalogue_id(17362),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
