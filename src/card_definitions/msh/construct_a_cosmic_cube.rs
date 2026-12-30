// Direct whole Plan program; player-control effects outlive their source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            &[
                Instruction::create_tokens(Card(5312), 1),
                Instruction::put_counters(Subject::Source, CounterKind::Plan, 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CounterThresholdCrossed {
                kind: CounterKind::Plan,
                threshold: 7,
            },
            &[
                Instruction::SacrificeSourceOrSkip { skip: 1 },
                Instruction::Reflexive { ability: 2 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::ControlTargetPlayerNextTurn],
        },
    ],
    ..CardRules::EMPTY
};
