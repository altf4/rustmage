const ARTIFACTS: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 16,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};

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
    fragments: &[StaticAbilityFragment::DynamicStats(0, STATS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        dynamic_stats: Some(STATS),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddTurnColorlessManaExceptNonArtifactSpells(
            AmountValue::Stat(StatValue::Count(ARTIFACTS)),
        )],
    }],
    ..CardRules::EMPTY
};
