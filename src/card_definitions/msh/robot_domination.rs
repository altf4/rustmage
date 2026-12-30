// Frozen Oracle and official notes; direct class absent from pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureCardsEnterYourGraveyard,
            &[
                Instruction::draw(1),
                Instruction::lose_life(1),
                Instruction::put_counters(Subject::Source, CounterKind::Plan, 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CounterThresholdCrossed {
                kind: CounterKind::Plan,
                threshold: 3,
            },
            &[
                Instruction::SacrificeSource,
                Instruction::create_tokens(Card(5388), 3),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
