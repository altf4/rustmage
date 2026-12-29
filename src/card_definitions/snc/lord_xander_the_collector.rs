const OPPONENT: TargetPlan = one(TargetRule::OPPONENT);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: OPPONENT,
            program: &[Instruction::ChooseHalf {
                players: PlayerSet::Targeted,
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::ANY,
                round_up: false,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksDefendingPlayer,
            &[Instruction::Mill(
                PlayerSet::EventPlayer,
                MillAmount::HalfLibraryRoundedDown,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: OPPONENT,
            program: &[Instruction::ChooseHalf {
                players: PlayerSet::Targeted,
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
                round_up: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
