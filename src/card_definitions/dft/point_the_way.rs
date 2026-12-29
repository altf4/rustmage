// Resolution samples controller speed even after the source is sacrificed as a cost.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::StartYourEngines],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
        },
        &[Instruction::SearchScaled {
            spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 0, true),
            maximum: AmountValue::Stat(StatValue::ControllerSpeed),
        }],
    )],
    ..CardRules::EMPTY
};
