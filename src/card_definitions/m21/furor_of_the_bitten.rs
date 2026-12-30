const BOOST: Stats = Stats {
    power: 2,
    toughness: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BOOST),
            StaticAbilityFragment::AttachedCreatureAttacksEachCombat,
        ],
    }],
    ..CardRules::EMPTY
};
