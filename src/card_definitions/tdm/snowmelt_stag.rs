pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2])),
        &[Instruction::cannot_be_blocked(Subject::Source)],
    )],
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Base,
        fragments: &[StaticAbilityFragment::BaseStatSetter(BaseStatSetter {
            power: Some(5),
            toughness: Some(2),
            own_turn: true,
            condition: None,
        })],
    }],
    ..CardRules::EMPTY
};
