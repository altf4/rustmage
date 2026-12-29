pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureKeywordActivation {
            keyword: Keywords::VIGILANCE,
            ability: 0,
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
