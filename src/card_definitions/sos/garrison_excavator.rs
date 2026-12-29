// Direct typed Oracle behavior; full XMage source pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardsLeaveGraveyard(0),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5350), 1)],
    }],
    ..CardRules::EMPTY
};
