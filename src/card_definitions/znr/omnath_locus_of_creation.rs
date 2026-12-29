pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfThisAbilityResolutionNumber { number: 1, skip: 1 },
                Instruction::gain_life(4),
                Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
                Instruction::AddMana(ManaProduction::Fixed([1, 1, 0, 1, 1, 0])),
                Instruction::IfThisAbilityResolutionNumber { number: 3, skip: 1 },
                Instruction::affect_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Opponent,
                        kinds: 64,
                    },
                    BattlefieldGroupEffect::Damage {
                        amount: AmountValue::Fixed(4),
                        players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                        target_amount: 0,
                    },
                ),
            ],
        },
    ],
    ..CardRules::EMPTY
};
