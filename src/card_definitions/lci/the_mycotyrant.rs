const FUNGI: CountFilter = CountFilter {
    subtype: Some("Fungus"),
    ..CountFilter::controlled(CREATURE_KIND)
};
const SAPROLINGS: CountFilter = CountFilter {
    subtype: Some("Saproling"),
    ..FUNGI
};
const SIZE: StatExpr = StatExpr {
    value: StatValue::CountUnion(&[FUNGI, SAPROLINGS]),
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(SIZE),
    toughness: Some(SIZE),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Cda,
    fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::TRAMPLE,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5292),
            amount: AmountValue::Stat(StatValue::DescendedThisTurn),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
