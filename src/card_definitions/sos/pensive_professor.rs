// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[
        TriggeredAbility::INCREMENT,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCountersAdded {
                kind: CounterKind::PlusOne,
                controller_only: false,
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
