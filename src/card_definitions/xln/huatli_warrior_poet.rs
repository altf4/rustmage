// Direct typed rules from the pinned Oracle and XMage sources.
const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets,
        program,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePower(CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                }),
            )],
        ),
        loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(12307),
                amount: 1,
                tapped: false,
            }],
        ),
        loyalty(
            0,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: usize::MAX,
            }),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::DamageDividedScaledRememberCreatures(AmountValue::ChosenX),
                Instruction::PreventDamagedCreaturesBlockingThisTurn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
