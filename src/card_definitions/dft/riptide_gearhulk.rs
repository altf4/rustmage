// Optional opposing target and owner-specific third-from-top insertion; prowess is independent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::OPPONENTS
                }),
            ),
            program: &[Instruction::PutTargetsInLibrary(LibraryPosition::FromTop(
                3,
            ))],
        },
    ],
    ..CardRules::EMPTY
};
