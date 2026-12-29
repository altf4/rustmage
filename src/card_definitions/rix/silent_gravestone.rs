pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeTargeted],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(4))
        },
        &[
            Instruction::ExileSourceAndGraveyards(PlayerSet::Each),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
