// Direct typed behavior from complete pinned Oracle and XMage sources.
const RHINOS: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::YOURS.with_subtype("Rhino"),
    Keywords::MENACE,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(RHINOS)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Swamp"),
            1,
        ))],
    )],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
