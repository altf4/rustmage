use rustmage_core::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::CreateTemporaryTokensThenCleanup {
                token: Card::from_catalogue_id(18438),
                amount: AmountValue::Fixed(2),
                keywords: Keywords::NONE,
                cleanup: TokenCleanup::NextEndStepExile { ability: 0 },
            }],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::Discard {
                    players: PlayerSet::Controller,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::Count),
                },
                Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
                ),
            ],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::ChosenX),
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ExileDelayedBattlefieldObjects],
    )],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
