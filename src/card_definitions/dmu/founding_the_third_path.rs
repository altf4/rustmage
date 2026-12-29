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
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::mill(PlayerSet::Targeted, 4)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            program: &[Instruction::ExileTargetCopyCastPaid],
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
