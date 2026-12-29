// Whole Plan: grouped tap event, ordered loot, threshold sacrifice and reflexive recovery.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreaturesBecomeTapped,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(1),
                Instruction::discard(1),
                Instruction::put_counters(Subject::Source, CounterKind::Plan, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CounterThresholdCrossed {
                kind: CounterKind::Plan,
                threshold: 4,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SacrificeSourceOrSkip { skip: 1 },
                Instruction::Reflexive { ability: 2 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(2, TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};
