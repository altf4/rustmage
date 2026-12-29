// Direct typed behavior from pinned Oracle and XMage sources.
const LAND_COUNT: StatExpr = StatExpr {
    value: StatValue::CONTROLLER_LANDS,
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(LAND_COUNT),
    toughness: Some(LAND_COUNT),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Cda,
    fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green; 2])),
            one(TargetRule::in_your_graveyard(LAND_KIND)),
            &[Instruction::ReturnSourceAndTargetsTapped],
        )
    }],
    ..CardRules::EMPTY
};
