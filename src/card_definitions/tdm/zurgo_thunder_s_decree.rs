// A live granted ability protects current controlled Warrior tokens at own end step.
const GRANT: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        subtype: Some("Warrior"),
        tokens: Some(true),
        ..CreatureFilter::YOURS
    },
    Keywords::CANT_BE_SACRIFICED,
)
.when(StatValue::ControllerEndStep);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Mobilize {
        token: Card(5255),
        amount: AmountValue::Fixed(2),
    }])],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
