pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
    }],
    activated: &[
        ActivatedAbility::equip_to(
            ManaCost::WHITE,
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Subtype("Soldier"),
            },
        ),
        ActivatedAbility::equip(generic(2)),
    ],
    ..CardRules::EMPTY
};
