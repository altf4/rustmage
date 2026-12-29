// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::nontoken(ARTIFACT_KIND)),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5538), 1)],
    }],
    ..CardRules::EMPTY
};
