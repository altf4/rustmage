// Followups bind only the exact successful entrant, then wait for our next end step.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 4,
            ..ObjectTarget::GRAVEYARD
        })),
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            ),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::MENACE
                    .union(Keywords::DEATHTOUCH)
                    .union(Keywords::HASTE),
                permanent: true,
            },
            Instruction::ScheduleEntryResultExile { own_end_step: true },
        ],
    }],
    ..CardRules::EMPTY
};
