const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::loyalty(amount),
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
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::CreateEmblems {
                players: PlayerSet::Opponent,
                factory: Card::from_catalogue_id(10916),
            }],
        ),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::WithoutSubtype("Elemental")],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(3),
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                    exile_if_dies: None,
                },
            }],
        ),
        loyalty(
            0,
            one(TargetRule::CREATURE_OR_PLANESWALKER),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::Damage {
                    amount: AmountValue::ChosenX,
                    mode: DamageMode::ExileIfDies(DamageExile::Permanents),
                },
            ],
        ),
    ],
    extras: &CardExtras {
        uncounterable: true,
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
