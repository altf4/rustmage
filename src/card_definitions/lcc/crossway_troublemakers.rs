// Direct typed behavior from complete Oracle and pinned XMage sources.
const ATTACKING_VAMPIRES: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        subtype: Some("Vampire"),
        attacking: true,
        ..CreatureFilter::YOURS
    },
    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
);
const STATIC_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(ATTACKING_VAMPIRES)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Vampire"],
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[Instruction::may_pay_life(2, 1), Instruction::draw(1)],
    )],
    static_groups: STATIC_GROUPS,
    ..CardRules::EMPTY
};
