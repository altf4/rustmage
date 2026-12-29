// Oracle and official Star Trek release notes; no pinned XMage class exists.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::OPPOSING_CREATURE),
        &[
            Instruction::TargetsExactlyX,
            Instruction::CreateTemporaryCopiesOfEachTarget {
                exceptions: CopyExceptions {
                    add_keywords: Keywords::CHANGELING,
                    ..CopyExceptions::NONE
                },
                keywords: Keywords::HASTE,
                exile_ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileDelayedBattlefieldObjects],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
