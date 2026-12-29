const OPPONENT_ARTIFACTS_ENTER_TAPPED: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OpponentEntryTapped(16)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    static_groups: OPPONENT_ARTIFACTS_ENTER_TAPPED,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        &[
            Instruction::ActivationXWithMinimum {
                symbols: 2,
                minimum: 0,
            },
            Instruction::DestroyManaValueExactly {
                kinds: ARTIFACT_KIND,
                excluded: 0,
                amount: AmountValue::ChosenX,
            },
        ],
    )],
    ..CardRules::EMPTY
};
