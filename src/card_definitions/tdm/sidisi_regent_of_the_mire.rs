// Source-audited direct typed definition; see paired provenance.
const GRAVE_CREATURE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeManaValue { value: None },
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueExactly {
            base: &GRAVE_CREATURE,
            amount: AmountValue::Sum(&[AmountValue::ChosenX, AmountValue::Fixed(1)]),
            value: None,
        }),
        program: &[
            Instruction::ActivationNonmanaX,
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
