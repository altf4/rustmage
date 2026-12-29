pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        first_layer: AbilityLayer::Rule,
        line: 0,
        fragments: &[StaticAbilityFragment::ControlledActivationReduction {
            kinds: ARTIFACT_KIND,
            amount: ActivationReductionAmount::FirstArtifactActivation(2),
            leave_one_mana: false,
        }],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[
                    Instruction::draw(2),
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::Discard,
                        players: PlayerSet::Controller,
                        filter: SacrificeFilter::ARTIFACT,
                        amount: AmountValue::Fixed(1),
                        optional_skip: Some(1),
                    },
                    Instruction::Skip(1),
                    Instruction::discard(2),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                one(TargetRule::ARTIFACT),
                &[Instruction::ChangeForm {
                    subject: Subject::Targets,
                    mode: AnimationTypeMode::AddCreatureWithBaseExceptSubtype("Vehicle"),
                    spec: &AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Unchanged,
                        base: Some((4, 4)),
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::Permanent,
                    },
                    colors: None,
                    base_size: None,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-6),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(7508))],
            )
        },
    ],
    ..CardRules::EMPTY
};
