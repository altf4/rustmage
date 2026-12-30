// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Stat {
                value: StatValue::Count(CountFilter {
                    exclude: CREATURE_KIND | LAND_KIND,
                    ..CountFilter::in_your_graveyard(0)
                }),
                factor: 1,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::AsThoughFlashWithGraveyardSubtype {
            subtype: "Lesson",
            minimum: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
