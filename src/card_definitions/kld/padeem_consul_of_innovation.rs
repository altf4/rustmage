pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_UPKEEP,
            guard: StepGuard::ControlsGreatestArtifactManaValue,
        },
        &[Instruction::draw(1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::controlled(ARTIFACT_KIND, false, Keywords::HEXPROOF),
        )],
    }],
    ..CardRules::EMPTY
};
