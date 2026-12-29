const ARTIFACTS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 16,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_ARTIFACT_ENTERS,
            targets: TargetPlan::NONE,
            program: &[Instruction::surveil(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: ARTIFACTS,
                    minimum: Some(4),
                    maximum: None,
                },
            },
            targets: one(TargetRule::in_your_graveyard(1)),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(ARTIFACTS),
                    minimum: 8,
                    skip: 1,
                },
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::TargetCreaturePower),
            ],
        },
    ],
    ..CardRules::EMPTY
};
