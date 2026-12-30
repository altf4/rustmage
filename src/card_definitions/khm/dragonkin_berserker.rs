pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BoastReductionPerControlledSubtype(
            "Dragon",
        )],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
            &[Instruction::create_tokens(Card::from_catalogue_id(5288), 1)],
        )
    }],
    ..CardRules::EMPTY
};
