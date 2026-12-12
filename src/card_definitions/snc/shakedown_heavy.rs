// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDrawForPlayer {
                player: PlayerSet::EventPlayer,
                skip: 3,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::UntapSource,
            Instruction::RemoveFromCombat(Subject::Source),
        ],
    }],
    ..CardRules::EMPTY
};
