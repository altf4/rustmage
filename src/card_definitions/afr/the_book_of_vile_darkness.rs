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
                    other: true,
                    kinds: 16,
                    keywords: Keywords::NONE,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    source_only: false,
                    artifact_enchantment_or_token: false,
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
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Expression {
                value: StatValue::GrossLifeLostThisTurn,
                minimum: Some(2),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5258),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
