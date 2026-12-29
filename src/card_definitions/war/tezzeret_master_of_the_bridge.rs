const ARTIFACTS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 16,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
});
const AFFINITY: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::AnyOf(&[CastFilter::Creature, CastFilter::Planeswalker]),
    amount: SpellReductionAmount::Stat {
        value: ARTIFACTS,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(AFFINITY)],
    }],
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::RememberCount(AmountValue::Stat(ARTIFACTS)),
                Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::RememberedCount),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
            ],
        ),
        loyalty(
            -3,
            one(TargetRule::in_your_graveyard(16)),
            &[Instruction::RETURN_TO_HAND],
        ),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(10),
                },
                Instruction::PutFilteredRememberedExiledPermanentsOntoBattlefield(
                    MilledFilter::Kinds(16),
                ),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
