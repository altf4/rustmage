// Printed spell-wide delve and cast-time mana-value life loss use shared rules.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::SpellDelve(CastFilter::Any)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[Instruction::LoseLife(
            PlayerSet::Controller,
            AmountValue::CastSpellManaValue,
        )],
    )],
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
