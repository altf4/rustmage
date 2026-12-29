const FORESTS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Forest"),
    ..CountFilter::controlled(0)
});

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
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::CreateSizedToken {
                token: Card(6680),
                size: AmountValue::SourceCounterQuantity(CounterKind::Loyalty),
            }],
        ),
        ActivatedAbility::loyalty(
            -1,
            one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::loyalty(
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
