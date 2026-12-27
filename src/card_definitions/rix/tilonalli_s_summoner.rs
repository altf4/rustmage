use rustmage_core::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayManaPlusX {
                    cost: ManaCost {
                        colored: [0, 0, 0, 1, 0, 0],
                        generic: 0,
                    },
                    skip: 1,
                },
                Instruction::CreateTokensThenCleanupScaled {
                    token: Card::from_catalogue_id(10915),
                    amount: AmountValue::ResolutionManaPaid,
                    attacking: true,
                    cleanup: TokenCleanup::NextEndStepExile { ability: 1 },
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::HasCitysBlessing,
                        minimum: None,
                        maximum: Some(0),
                    },
                    skip: 1,
                },
                Instruction::ExileDelayedBattlefieldObjects,
            ],
        },
    ],
    ..CardRules::EMPTY
};
