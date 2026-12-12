pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalOnce(&[
            SpellMode {
                text: "Each player sacrifices a creature.",
                targets: TargetPlan::NONE,
                program: &[Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Each,
                    filter: SacrificeFilter {
                        kinds: 1,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        other: false,
                        subtype: None,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: None,
                }],
            },
            SpellMode {
                text: "Draw a card and lose 1 life.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::Draw(PlayerSet::Controller, 1),
                    Instruction::LoseLife(PlayerSet::Controller, 1),
                ],
            },
            SpellMode {
                text: "Transform Henrika.",
                targets: TargetPlan::NONE,
                program: &[Instruction::TransformSource],
            },
        ])],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
