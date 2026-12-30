pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantPayLifeForSpellsOrNonmanaAbilities],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana_and_tap(ManaCost::ZERO)
            },
            &[
                Instruction::ActivationX,
                Instruction::DestroyNonlandsAtMostManaValue(AmountValue::ChosenX),
            ],
        )
    }],
    ..CardRules::EMPTY
};
