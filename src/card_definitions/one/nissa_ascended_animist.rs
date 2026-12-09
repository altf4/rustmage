const CREATURES: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};

const FORESTS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Forest"),
    basic: false,
    other: false,
    cards_only: false,
});

const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Compleated,
        )],
    }],
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::CreateSizedToken {
                token: Card(6680),
                size: AmountValue::SourceCounterQuantity(CounterKind::Loyalty),
            }],
        ),
        loyalty(-1, one(object(16 | 32)), &[Instruction::Destroy]),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::GrowCreaturesScaled {
                    filter: CREATURES,
                    excluding_subtype: None,
                    amount: AmountValue::Stat(FORESTS),
                    power: 1,
                    toughness: 1,
                },
                Instruction::GrantCreatures {
                    filter: CREATURES,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 7,
        phyrexian_spell_symbols: &[
            PhyrexianSymbol::Mono(ChoiceColor::Green),
            PhyrexianSymbol::Mono(ChoiceColor::Green),
        ],
        replacement_effects: &[ReplacementSpec::Compleated],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
