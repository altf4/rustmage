pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(6),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(ARTIFACT_KIND | ENCHANTMENT_KIND),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            )),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};
