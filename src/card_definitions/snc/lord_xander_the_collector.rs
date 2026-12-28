const OPPONENT: TargetPlan = one(TargetRule::Player {
    opponent_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: OPPONENT,
            program: &[Instruction::ChooseHalfRoundedDown {
                players: PlayerSet::Targeted,
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::ANY,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksDefendingPlayer,
            targets: TargetPlan::NONE,
            program: &[Instruction::Mill(
                PlayerSet::EventPlayer,
                MillAmount::HalfLibraryRoundedDown,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: OPPONENT,
            program: &[Instruction::ChooseHalfRoundedDown {
                players: PlayerSet::Targeted,
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};
