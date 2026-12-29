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
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                0,
            )],
        ),
        loyalty(-3, one(TargetRule::CREATURE), &[Instruction::DESTROY]),
        loyalty(
            -10,
            TargetPlan::NONE,
            &[
                Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::DEATHTOUCH),
                Instruction::affect_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    BattlefieldGroupEffect::GrantTrigger {
                        stats: Stats {
                            power: 0,
                            toughness: 0,
                        },
                        keywords: Keywords::NONE,
                        ability: 0,
                    },
                ),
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
