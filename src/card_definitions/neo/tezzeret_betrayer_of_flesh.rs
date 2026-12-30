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
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::draw(2),
                Instruction::DiscardOneMatchingOr {
                    filter: SearchFilter::Artifact,
                    otherwise: 2,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::ARTIFACT),
            &[Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::AddCreatureWithBaseExceptSubtype("Vehicle"),
                spec: &AnimationSpec {
                    artifact: true,
                    base: Some((4, 4)),
                    ..AnimationSpec::PERMANENT
                },
                colors: None,
                base_size: None,
            }],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(7508))],
        ),
    ],
    ..CardRules::EMPTY
};
