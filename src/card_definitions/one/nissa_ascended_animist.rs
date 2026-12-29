const FORESTS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Forest"),
    ..CountFilter::controlled(0)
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
        loyalty(
            -1,
            one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            &[Instruction::DESTROY],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Stat(FORESTS),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 7,
        phyrexian_spell_symbols: &[
            PhyrexianSymbol::Mono(ChoiceColor::Green),
            PhyrexianSymbol::Mono(ChoiceColor::Green),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
