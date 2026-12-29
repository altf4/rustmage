const STATS: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
        multiplier: 1,
        offset: 0,
    }),
    toughness: Some(StatExpr {
        value: StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
        multiplier: 1,
        offset: 0,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::All,
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::UntilCount {
                kinds: CREATURE_KIND,
                amount: AmountValue::ChosenX,
            },
            destination: LibraryPickDestination::Graveyard,
            public: true,
            maximum_mana_value: None,
        })],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
