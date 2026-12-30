const LANDS: ScalingModifier = ScalingModifier::source(
    StatValue::CountUnion(&[
        CountFilter::controlled(LAND_KIND),
        CountFilter::in_your_graveyard(LAND_KIND),
    ]),
    1,
    1,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(LANDS)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnLands(2),
                    filter: SacrificeFilter::LAND,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};
