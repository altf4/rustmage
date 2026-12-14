const PARTY_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::PartySize,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::IntrinsicCreatureSubtypes(&[
                "Cleric", "Rogue", "Warrior", "Wizard",
            ])],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(0, PARTY_DISCOUNT)],
        },
    ],
    extras: &CardExtras {
        cost_reductions: &[PARTY_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
