// Full frozen Oracle/official notes. No direct Taskmaster Java class exists in the pinned tree.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Main1,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                TargetRule::CREATURE,
                TargetRule::Filtered {
                    base: &TargetRule::graveyard(1, TargetRelation::Any),
                    predicate: &TargetPredicate::Nontoken,
                },
            ]),
        ),
        program: &[Instruction::BecomeCopy(InPlaceCopySpec {
            recipient_group: None,
            blueprint_group: 0,
            overrides: crate::engine::CopyOverrides {
                name: Some("Taskmaster, Mercenary Mimic"),
                legendary: Some(true),
                kinds: Some(1),
                types: Some(crate::engine::CopyTypes {
                    replace: true,
                    human_villain: true,
                    mercenary: true,
                    nightmare: false,
                    golem: false,
                    fractal: false,
                    zombie: false,
                    mutant: false,
                }),
                keywords: Keywords::NONE,
            },
            add_kinds: 0,
            base: None,
            next_turn: true,
        })],
    }],
    ..CardRules::EMPTY
};
