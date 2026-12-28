// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::ManifestDread],
        },
        TriggeredAbility {
            condition: TriggerCondition::FilteredEntersYou(EntryPredicate::FaceDown),
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                1,
                true,
            ))],
        },
    ],
    ..CardRules::EMPTY
};
