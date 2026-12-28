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
            &[Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 1,
                toughness: 0,
            }],
        ),
        loyalty(-3, one(TargetRule::Creature), &[Instruction::Destroy]),
        loyalty(
            -10,
            TargetPlan::NONE,
            &[
                Instruction::GrantControlledCreaturesThisTurn(Keywords::DEATHTOUCH),
                Instruction::BoostControlledPermanentsAndGrantTrigger {
                    filter: ControlledPermanentFilter {
                        all_kinds: 1,
                        ..ControlledPermanentFilter::ANY
                    },
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::NONE,
                    trigger: 0,
                },
            ],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SourceDealtDamageToOpponent),
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::DamagedPlayer)],
    }],
    ..CardRules::EMPTY
};
