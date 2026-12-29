// Direct typed behavior from the paired Oracle and pinned XMage sources.
const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Colors {
        filter: &CastFilter::Any,
        mask: colors::BLACK,
    },
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: STATIC,
    extras: &CardExtras {
        zone_replacement: Some(
            ZoneReplacementRule::ExileOpposingNontokenCreatureDeathLinked { life: 2 },
        ),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black; 2]))
        },
        one(TargetRule::LinkedExileCreature {
            ability_origin: None,
        }),
        &[Instruction::ReturnExiledTargetTappedWithCounters(&[(
            CounterKind::PlusOne,
            2,
        )])],
    )],
    ..CardRules::EMPTY
};
