pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpendManaAsAnyColor],
    }],
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::colorless(5))]),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(5))
            },
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0))),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
