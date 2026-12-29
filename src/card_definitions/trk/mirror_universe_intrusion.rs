// Oracle and official Star Trek release notes: kicked mode targets a player, no creatures.
const MENACING_COPY: CopyExceptions = CopyExceptions {
    add_keywords: Keywords::MENACE,
    ..CopyExceptions::NONE
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPOSING_CREATURE),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::CopyTargetPlayersCreaturesWithExceptions(MENACING_COPY),
            Instruction::Skip(1),
            Instruction::CreateCopyTokenWithExceptions {
                subject: Subject::Targets,
                amount: 1,
                exceptions: MENACING_COPY,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 1, 1, 0, 0, 0],
            generic: 4,
        }),
        kicked_targets: Some(one(TargetRule::OPPONENT)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
