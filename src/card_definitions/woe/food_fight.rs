// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledArtifactActivation(0)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::Any),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Sum(&[
                StatValue::Fixed(1),
                StatValue::NamedCount {
                    filter: CountFilter::controlled(0),
                    name: "Food Fight",
                },
            ]),
        ))],
    )],
    ..CardRules::EMPTY
};
