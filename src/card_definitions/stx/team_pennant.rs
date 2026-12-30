const BONUS: Stats = Stats {
    power: 1,
    toughness: 1,
};
const ABILITIES: Keywords = Keywords::VIGILANCE.union(Keywords::TRAMPLE);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(BONUS),
        StaticAbilityFragment::AttachmentKeywords(ABILITIES),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[
        ActivatedAbility::equip_to(
            generic(1),
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Token,
            },
        ),
        ActivatedAbility::equip(generic(3)),
    ],
    ..CardRules::EMPTY
};
