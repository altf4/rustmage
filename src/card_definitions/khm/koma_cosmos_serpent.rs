pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_UPKEEP,
        &[Instruction::create_tokens(Card::from_catalogue_id(5335), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                other: true,
                subtype: Some("Serpent"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        &[Instruction::modal(&[
            SpellMode {
                text: "Tap and prevent activations",
                targets: one(TargetRule::PERMANENT),
                program: &[
                    Instruction::Tap(Subject::Targets),
                    Instruction::PreventTargetActivationsUntilCleanup,
                ],
            },
            SpellMode::untargeted(
                "Gain indestructible",
                &[Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::INDESTRUCTIBLE,
                }],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
