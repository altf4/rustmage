pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Bird"]),
        )),
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
            },
        ),
        program: &[Instruction::BlinkUntilEndStepWithCounter {
            counter: CounterKind::Flying,
            actual_exile_only: true,
        }],
    }],
    ..CardRules::EMPTY
};
