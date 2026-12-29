pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    extras: &CardExtras {
        activation_turn_limits: &[(0, 2)],

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
