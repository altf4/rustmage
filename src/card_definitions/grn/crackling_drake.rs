const SPELLS_OWNED: StatValue = StatValue::CountUnion(&[
    CountFilter {
        zone: CountZone::Graveyard,
        relation: 0,
        kind: 4 | 8,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    },
    CountFilter {
        zone: CountZone::Exile,
        relation: 0,
        kind: 4 | 8,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    },
]);
const SPELL_POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: SPELLS_OWNED,
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, SPELL_POWER)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(SPELL_POWER),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
