const fn controlled(subtype: &'static str) -> CountFilter {
    CountFilter {
        zone: CountZone::Battlefield,
        relation: CastRelation::You,
        kind: 0,
        exclude: 0,
        subtype: Some(subtype),
        other: false,
        basic: false,
        cards_only: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached_creature(
                StatValue::CountUnion(&[
                    controlled("Dwarf"),
                    controlled("Equipment"),
                    controlled("Vehicle"),
                ]),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
