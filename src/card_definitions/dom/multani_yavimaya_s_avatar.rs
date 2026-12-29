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
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],

            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnLands(2),
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
