// Direct typed rules from the pinned Oracle and XMage sources.
const CREATURE_COUNT: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 1,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: false,
    }),
    multiplier: 2,
    offset: 0,
};
const MYRIARCH_STATS: DynamicStats = DynamicStats {
    power: Some(CREATURE_COUNT),
    toughness: Some(CREATURE_COUNT),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        dynamic_stats: Some(MYRIARCH_STATS),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, MYRIARCH_STATS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantSourceKeywordsFromControlledCreatures(
            Keywords::FLYING.union(Keywords::FIRST_STRIKE.union(Keywords::DOUBLE_STRIKE.union(
                Keywords::DEATHTOUCH.union(Keywords::HASTE.union(
                    Keywords::HEXPROOF_ABILITIES.union(Keywords::INDESTRUCTIBLE.union(
                        Keywords::LIFELINK.union(Keywords::MENACE.union(
                            Keywords::REACH.union(Keywords::TRAMPLE.union(Keywords::VIGILANCE)),
                        )),
                    )),
                )),
            ))),
        )],
    }],
    ..CardRules::EMPTY
};
