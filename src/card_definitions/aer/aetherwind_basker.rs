// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO,
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 1,
            }),
            Instruction::grow(Subject::Source, 1, 1),
        ],
    )],
    ..CardRules::EMPTY
};
