// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RevealUntilLandToGraveyard(PlayerSet::Opponent)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(StatExpr {
                value: StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
                multiplier: 1,
                offset: 0,
            }),
            toughness: Some(StatExpr {
                value: StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
                multiplier: 1,
                offset: 0,
            }),
        })],
    }],
    ..CardRules::EMPTY
};
