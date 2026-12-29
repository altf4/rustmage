// The back face of The Legend of Kyoshi.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::controlled(2, false, Keywords::TRAMPLE.union(Keywords::HEXPROOF)),
        )],
    }],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::TapGreatestControlledCreaturePower {
            colors: colors::ALL,
        },
    )])],
    ..CardRules::EMPTY
};
