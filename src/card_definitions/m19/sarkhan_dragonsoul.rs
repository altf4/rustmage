// Direct typed behavior from the paired Oracle and pinned XMage sources.
const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::DamageBattlefieldAndTargets {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: Some(PlayerSet::Opponent),
                amount: 1,
                target_amount: 0,
            }],
        ),
        loyalty(
            -3,
            one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                object(PLANESWALKER_KIND as u8),
            ])),
            &[Instruction::Damage(4)],
        ),
        loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::Search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Creature,
                    SearchFilter::Subtype("Dragon"),
                ]),
                maximum: u64::MAX,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            })],
        ),
    ],
    ..CardRules::EMPTY
};
