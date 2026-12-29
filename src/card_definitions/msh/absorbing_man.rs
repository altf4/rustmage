// Complete frozen Oracle and direct pinned Java; owned in-place copies preserve physical identity.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Main1,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                object(18),
                TargetRule::Filtered {
                    base: &object(32),
                    predicate: &TargetPredicate::WithoutSubtype("Aura"),
                },
            ]),
        ),
        program: &[Instruction::BecomeCopy(InPlaceCopySpec {
            recipient_group: None,
            blueprint_group: 0,
            overrides: crate::engine::CopyOverrides {
                name: Some("Absorbing Man"),
                legendary: Some(true),
                kinds: None,
                types: Some(crate::engine::CopyTypes {
                    replace: false,
                    human_villain: true,
                    mercenary: false,
                    nightmare: false,
                    golem: false,
                    fractal: false,
                    zombie: false,
                    mutant: false,
                }),
                keywords: Keywords::VIGILANCE,
            },
            add_kinds: 1,
            base: Some((4, 4)),
            next_turn: true,
        })],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
