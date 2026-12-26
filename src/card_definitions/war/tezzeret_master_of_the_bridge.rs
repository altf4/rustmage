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
        fragments: &[StaticAbilityFragment::CostReduction(0, AFFINITY)],
    }],
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::RememberCount(AmountValue::Stat(ARTIFACTS)),
                Instruction::DamagePlayersScaled(PlayerSet::Opponent, AmountValue::RememberedCount),
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
            ],
        ),
        loyalty(
            -3,
            one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 16,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            &[Instruction::ReturnToHand],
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
                    RecoveryFilter::Kinds(16),
                ),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        cost_reductions: &[AFFINITY],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
