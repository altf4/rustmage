// Source-audited direct typed definition; see the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::CardsLeaveGraveyard(0),
        }),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
