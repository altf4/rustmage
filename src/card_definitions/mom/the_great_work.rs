// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    deck_limit: None,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 1,
                },
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(3),
                    players: GroupDamagePlayers::BeforePermanents(PlayerSet::Targeted),
                    target_amount: 0,
                },
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrantInstantSorceryFromAnyGraveyardThisTurn,
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
