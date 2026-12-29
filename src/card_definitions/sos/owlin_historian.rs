// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::surveil(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::CardsLeaveGraveyard(0),
            &[Instruction::grow(Subject::Source, 1, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
