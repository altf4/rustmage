const ARTIFACTS: CountFilter = CountFilter::controlled(ARTIFACT_KIND);

const ARTIFACT_VALUE: StatExpr = StatExpr {
    value: StatValue::GreatestManaValue(ARTIFACTS),
    multiplier: 1,
    offset: 0,
};

const STATS: DynamicStats = DynamicStats {
    power: Some(ARTIFACT_VALUE),
    toughness: Some(ARTIFACT_VALUE),
};

const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Cda,
    fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddTurnColorlessManaExceptNonArtifactSpells(
            AmountValue::Stat(StatValue::Count(ARTIFACTS)),
        )],
    }],
    ..CardRules::EMPTY
};
