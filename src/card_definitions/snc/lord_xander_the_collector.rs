const OPPONENT: TargetPlan = one(TargetRule::Player {
    opponent_only: true,
});
const ALL: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: OPPONENT,
            program: &[Instruction::ChooseHalfRoundedDown {
                players: PlayerSet::Targeted,
                kind: EffectChoiceKind::Discard,
                filter: ALL,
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
                    ..ALL
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};
