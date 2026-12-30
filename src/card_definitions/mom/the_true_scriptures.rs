pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::up_to(
                1,
                TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND),
            ),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(3)),
                Instruction::mill(PlayerSet::Opponent, 3),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::ReturnGraveyardCreatures {
                    players: PlayerSet::Each,
                    maximum_mana_value: u64::MAX,
                },
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: false,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
