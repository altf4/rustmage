pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileSourceAndNamedArtifacts([
                    "Eye of Vecna",
                    "Hand of Vecna",
                ]),
                filter: SacrificeFilter {
                    kinds: ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokenWithPaidExileTriggers(
            Card::from_catalogue_id(8686),
        )],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::GrossLifeLostThisTurn, 2),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
    }],
    ..CardRules::EMPTY
};
