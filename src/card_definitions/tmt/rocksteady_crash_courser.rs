// Direct typed behavior from complete pinned Oracle and XMage sources.
const SELF: KeywordGrant = KeywordGrant::source(Keywords::MAX_ONE_BLOCKER);
const BOARS: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::YOURS.with_subtype("Boar"),
    Keywords::MAX_ONE_BLOCKER,
);
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(SELF)],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(BOARS)],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Forest"),
            1,
        ))],
    )],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
