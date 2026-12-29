// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_for(PlayerSet::EventPlayer, 3),
            Instruction::draw(1),
            Instruction::Untap(Subject::Source),
            Instruction::RemoveFromCombat(Subject::Source),
        ],
    }],
    ..CardRules::EMPTY
};
