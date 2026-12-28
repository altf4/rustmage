pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5335), 1)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                other: true,
                subtype: Some("Serpent"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Tap and prevent activations",
                targets: one(object(0)),
                program: &[
                    Instruction::Tap,
                    Instruction::PreventTargetActivationsUntilCleanup,
                ],
            },
            SpellMode {
                text: "Gain indestructible",
                targets: TargetPlan::NONE,
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::INDESTRUCTIBLE,
                }],
            },
        ])],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
