pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfThisAbilityResolutionNumber { number: 1, skip: 1 },
                Instruction::GainLife(PlayerSet::Controller, 4),
                Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
                Instruction::AddMana(ManaProduction::Fixed([1, 1, 0, 1, 1, 0])),
                Instruction::IfThisAbilityResolutionNumber { number: 3, skip: 1 },
                Instruction::DamagePlayersAndPermanents {
                    players: PlayerSet::Opponent,
                    permanent_controllers: PlayerSet::Opponent,
                    kinds: 64,
                    amount: AmountValue::Fixed(4),
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
