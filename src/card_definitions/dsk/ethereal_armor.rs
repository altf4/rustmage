pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                StatValue::Count(CountFilter::controlled(ENCHANTMENT_KIND)),
                1,
                1,
            )),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FIRST_STRIKE),
        ],
    }],
    ..CardRules::EMPTY
};
