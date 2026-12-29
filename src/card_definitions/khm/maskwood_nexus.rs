pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AllCreatureSubtypesAcrossZones],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(9297), 1)],
    )],
    ..CardRules::EMPTY
};
