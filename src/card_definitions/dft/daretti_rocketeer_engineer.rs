// Complete Oracle/XMage: all-zone characteristic power and a target chosen before optional payment.
const DYNAMIC: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::GreatestManaValue(CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 16,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: false,
        }),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Cda,
    fragments: &[StaticAbilityFragment::DynamicStats(DYNAMIC)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: one(TargetRule::in_your_graveyard(16)),
        program: &[
            Instruction::may_sacrifice(SacrificeFilter::ARTIFACT, 1),
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
    }],
    ..CardRules::EMPTY
};
