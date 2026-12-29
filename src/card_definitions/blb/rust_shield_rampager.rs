// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfOffspring,
        &[Instruction::CreateCopyTokenWithExceptions {
            subject: Subject::Source,
            amount: 1,
            exceptions: CopyExceptions {
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            },
        }],
    )],
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5250)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
