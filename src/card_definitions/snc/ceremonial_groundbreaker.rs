const STATS: Stats = Stats {
    power: 2,
    toughness: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
            StaticAbilityFragment::AttachmentStats(STATS),
        ],
    }],
    activated: &[
        ActivatedAbility::equip_to(
            generic(1),
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Subtype("Citizen"),
            },
        ),
        ActivatedAbility::equip(generic(3)),
    ],
    ..CardRules::EMPTY
};
