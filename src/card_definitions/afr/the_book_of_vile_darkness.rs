pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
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
            ..ActivationCost::TAP
        },
        &[Instruction::CreateTokenWithPaidExileTriggers(
            Card::from_catalogue_id(8686),
        )],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::GrossLifeLostThisTurn, 2),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
    )],
    ..CardRules::EMPTY
};
