pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::SurveilledThisTurn, 1),
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::DEATHTOUCH).when(StatValue::SurveilledThisTurn),
        )],
    }],
    ..CardRules::EMPTY
};
