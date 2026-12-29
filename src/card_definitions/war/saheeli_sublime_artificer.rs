pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5487), 1)],
    )],
    activated: &[ActivatedAbility::loyalty(
        -2,
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::your_permanent(ARTIFACT_KIND)),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND),
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::BecomeCopy(InPlaceCopySpec {
            recipient_group: Some(0),
            blueprint_group: 1,
            overrides: crate::engine::CopyOverrides::NONE,
            add_kinds: ARTIFACT_KIND,
            base: None,
            next_turn: false,
        })],
    )],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
