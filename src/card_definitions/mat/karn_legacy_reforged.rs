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
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::AddManaScaled {
            players: PlayerSet::Controller,
            unit: ManaUnit::Colorless,
            amount: AmountValue::Stat(StatValue::Count(ARTIFACTS)),
            quality: &ManaQuality {
                restriction: ManaRestriction::ExceptNonArtifactSpells,
                ..ManaQuality::THROUGH_TURN
            },
        }],
    )],
    ..CardRules::EMPTY
};
