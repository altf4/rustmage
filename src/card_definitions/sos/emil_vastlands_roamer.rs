// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CounterKeywords(
            CounterGrant::plus_one(Keywords::TRAMPLE),
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green]))
        },
        &[Instruction::CreateTokensWithCounters {
            token: Card::SosFractalToken,
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Stat(StatValue::DistinctNames(CountFilter::controlled(
                LAND_KIND,
            ))),
        }],
    )],
    ..CardRules::EMPTY
};
