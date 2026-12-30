pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Green])),
        &[Instruction::TransformSource],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(1))],
    }],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
