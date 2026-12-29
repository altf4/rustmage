pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
        ],
    ),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::FlashAfterCrime),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
