pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Knight")],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White; 2])),
        &[Instruction::grant_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Knight"),
                ..BattlefieldFilter::YOURS
            }]),
            Keywords::DOUBLE_STRIKE,
        )],
    )],
    ..CardRules::EMPTY
};
