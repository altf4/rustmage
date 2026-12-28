pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::scry(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::OtherFilteredEntersYou(
                EntryPredicate::ArtifactManaValueAtLeast(3),
            ),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5345), 1)],
        },
    ],
    ..CardRules::EMPTY
};
