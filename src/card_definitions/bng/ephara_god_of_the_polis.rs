pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::WHITE | colors::BLUE,
            minimum: 7,
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AnotherCreatureEnteredLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
