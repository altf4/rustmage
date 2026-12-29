// Pinned Oracle and XMage; gated pending proliferate replacement and interaction validation.
const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Planeswalker,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: GROUPS,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &ChoiceColor::ALL))
        },
        &[Instruction::Proliferate(AmountValue::Stat(
            StatValue::DistinctControlledPlaneswalkerTypes,
        ))],
    )],
    ..CardRules::EMPTY
};
