// Complete frozen Oracle and direct pinned Java; owned in-place copies preserve physical identity.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_FIRST_MAIN,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                object(LAND_KIND | ARTIFACT_KIND),
                TargetRule::Filtered {
                    base: &TargetRule::ENCHANTMENT,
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
            add_kinds: CREATURE_KIND,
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
