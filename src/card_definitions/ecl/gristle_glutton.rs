// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::BlightCost(1),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::TAP
        },
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::ControllerHandSize, 1),
                skip: 2,
            },
            Instruction::discard(1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
