const DOUBLER: ReplacementSpec = ReplacementSpec::DoubleOpponentNoncombatDamage;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLER)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardCards(printed_nonzero!(2)),
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red; 2]))
        },
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Red),
            Instruction::PhyrexianActivationCost(ChoiceColor::Red),
            Instruction::put_counters(Subject::Source, CounterKind::Indestructible, 1),
        ],
    )],
    ..CardRules::EMPTY
};
