// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DEATHTOUCH,
            },
            Instruction::DelayTargetEvent {
                event: DelayedTargetEvent::CreatureDamagedBySubjectDies,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::LoseLife(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};
