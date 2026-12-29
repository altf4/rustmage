pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        cycling: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::White])],
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
            },
            &[Instruction::draw(1)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached_creature(
                StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                1,
                1,
            ),
        )],
    }],

    ..CardRules::EMPTY
};
