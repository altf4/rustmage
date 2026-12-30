pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::OpponentCreatureTappedByYou {
                one_or_more: true,
            }),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
