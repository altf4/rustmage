// Complete frozen Oracle and pinned XMage behavior, with exact tapped owner returns.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::ARTIFACT_OR_CREATURE,
                    predicate: &TargetPredicate::Nontoken,
                },
            ),
            program: &[Instruction::BlinkImmediately {
                counter: None,
                tapped: true,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Equipment"])),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
