pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::CastFilteredHandFree(
                CastFilter::ManaValueMaximum {
                    filter: &CastFilter::ManaValueMinimum {
                        filter: &CastFilter::InstantSorcery,
                        minimum: 1,
                    },
                    maximum: 2,
                },
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(4))],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 4 | 8,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::ExileTargetCopyCastPaid],
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
