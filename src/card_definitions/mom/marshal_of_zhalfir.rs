pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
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
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(
            0,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
