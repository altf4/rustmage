const SPELLS_OWNED: StatValue = StatValue::CountUnion(&[
    CountFilter::in_your_graveyard(INSTANT_OR_SORCERY),
    CountFilter::exile(CastRelation::You, INSTANT_OR_SORCERY),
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
        program: &[Instruction::draw(1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(SPELL_POWER)],
    }],
    ..CardRules::EMPTY
};
