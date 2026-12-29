// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::INCREMENT,
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            &[
                Instruction::may(1),
                Instruction::PayXReflexive { ability: 2 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OTHER_CREATURE),
            program: &[Instruction::MoveCountersFromSource {
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            }],
        },
    ],
    ..CardRules::EMPTY
};
